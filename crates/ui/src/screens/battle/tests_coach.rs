//! Package 61's tests of the tutorial's coach on the Battle screen (SPECS.md
//! section 10.17; UI26): whose the pointer is over the panel, and the
//! accessibility checks with the panel shown. The module is a child of
//! `tests.rs` and uses its battle and helpers; the coach is begun before
//! the screen's frame and finished after it, as the router does.

use camera::{ScreenPoint, screen_to_world};

use super::*;
use crate::Screen;
use crate::base::access::harness::{Checks, Shown, check_screen_with, driven_harness_from};
use crate::base::pieces::coach::{self as the_coach, Coach};

/// The match ID of the sample match's view.
const MATCH: protocol::MatchId = protocol::MatchId([7; 16]);

/// The screen's state with the coach's.
type Tutored = (State, Coach);

/// The screen with the coach around it.
fn tutored_show(context: &mut ScreenContext<'_, '_>, (state, coach): &mut Tutored) {
    the_coach::around(context, coach, Screen::Battle, |context| {
        show(context, state);
    });
}

/// The coach at step 8, the Battle screen's.
fn at_step_8() -> Tutored {
    (State::default(), Coach::at_step(MATCH, 7))
}

/// The tests' fixture in the tutorial's match, or outside it.
fn fixture_in(tutorial: bool) -> Fixture {
    let mut fixture = fixture();
    fixture.app.tutorial = tutorial;
    fixture
}

fn against_ai<'a>(sample: &'a SampleMatch, battle: &'a BattleState) -> View<'a> {
    let mut view = sample.view(battle_phase(battle, BattleSpeed::X1), online(None));
    set_mode(&mut view, PlayMode::AgainstAi);
    view
}

fn selected(harness: &egui_kittest::Harness<'_, Shown<Driven<Tutored>>>) -> Option<UnitId> {
    harness.state().state.state.0.selected
}

fn carded(harness: &egui_kittest::Harness<'_, Shown<Driven<Tutored>>>) -> Vec<UnitId> {
    harness.state().out.world.carded_units.clone()
}

fn click_at(harness: &mut egui_kittest::Harness<'_, Shown<Driven<Tutored>>>, at: egui::Pos2) {
    harness.hover_at(at);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run_ok();
}

/// "A panel ... over the field and its marks": the pointer over the coach
/// panel is the panel's, not the arena's beneath it. With a unit standing
/// under "Leave tutorial", pointing there shows no card, and a click
/// presses the button and neither selects the unit nor clears a selection.
/// Outside the tutorial the same point is the unit's.
#[test]
fn section_10_17_the_pointer_over_the_panel_is_not_the_arenas() {
    let sample = SampleMatch::new();
    let mut battle = sample_battle(&sample);
    // Where "Leave tutorial" is, and what the camera shows there.
    let (button, arena) = {
        let view = against_ai(&sample, &battle);
        let harness = driven_harness_from(&view, fixture_in(true), at_step_8(), tutored_show);
        let button = harness.get_by_label("Leave tutorial").rect().center();
        (button, harness.state().state.arena_view)
    };
    let under = screen_to_world(
        &camera(),
        arena,
        ScreenPoint {
            x: button.x,
            y: button.y,
        },
    );
    // A Shield stands under the button, and a Striker stays where it was.
    battle.unit_mut(UnitId(4)).expect("a Shield").pos = at(under.x as i32, under.y as i32);
    let striker = on_screen(arena, unit_pos(&battle, 1));

    let view = against_ai(&sample, &battle);
    let mut harness = driven_harness_from(&view, fixture_in(true), at_step_8(), tutored_show);
    assert!(shows(&harness, "Tutorial · step 8 of 14"));
    harness.hover_at(button);
    harness.run_ok();
    assert!(!shows(&harness, "This round"), "no card over the panel");
    assert_eq!(carded(&harness), []);

    // A selection made on the field stays when the panel is clicked.
    click_at(&mut harness, striker);
    assert_eq!(selected(&harness), Some(UnitId(1)));
    click_at(&mut harness, button);
    assert!(shows(&harness, "Leave the tutorial?"), "the button's click");
    assert_eq!(selected(&harness), Some(UnitId(1)));

    // The same point with no coach: the Shield's.
    let mut plain = driven_harness_from(&view, fixture_in(false), at_step_8(), tutored_show);
    assert!(!shows(&plain, "Leave tutorial"));
    plain.hover_at(button);
    plain.run_ok();
    assert_eq!(carded(&plain), [UnitId(4)]);
    click_at(&mut plain, button);
    assert_eq!(selected(&plain), Some(UnitId(4)));
}

/// R11.8: the Battle screen with the coach panel over it, and with "Leave
/// the tutorial?" asked, passes the checks at every scale.
#[test]
fn r11_8_the_battle_with_the_coach_passes_the_checks() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = against_ai(&sample, &battle);
    let fixture = fixture_in(true);
    check_screen_with(&view, &fixture, Checks::STANDARD, at_step_8, tutored_show);
    let asking = || (State::default(), Coach::asking_at(MATCH, 6));
    check_screen_with(&view, &fixture, Checks::STANDARD, asking, tutored_show);
}
