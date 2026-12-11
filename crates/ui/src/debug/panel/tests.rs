//! SPECS.md section 13.7, the debug panel: a check box for each view, out
//! in `UiOutput::debug_views`; none works in an online match.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use session::view::{OnlineView, Place, PlayMode, View};
use sim::TeamId;

use super::{State, show};
use crate::base::access::harness::{
    Fixture, SampleMatch, Shown, ban_phase, focused_stop, press, screen_harness,
};
use crate::debug::DebugViewChoices;

fn harness<'a>(view: &'a View<'a>) -> Harness<'a, Shown<State>> {
    let mut harness = screen_harness(
        view,
        Fixture::default(),
        100,
        egui::vec2(1280.0, 720.0),
        State::default(),
        show,
    );
    harness.run_ok();
    harness
}

fn click(harness: &mut Harness<'_, Shown<State>>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_ok();
}

fn menu() -> View<'static> {
    View {
        place: Place::Menu,
        online: OnlineView::default(),
    }
}

#[test]
fn section_13_7_nothing_is_checked_at_first() {
    let view = menu();
    let harness = harness(&view);
    assert_eq!(harness.state().out.debug_views, DebugViewChoices::default());
    for label in [
        "Distance field",
        "Uniform grid",
        "Unit IDs",
        "Targets",
        "Hit discs",
    ] {
        assert!(
            harness
                .query_by_role_and_label(Role::CheckBox, label)
                .is_some(),
            "{label}"
        );
    }
}

/// Each check box turns its view on; the distance field is that of the
/// chosen team.
#[test]
fn section_13_7_each_check_box_turns_its_view_on() {
    let sample = SampleMatch::new();
    let mut view = sample.view(ban_phase(), OnlineView::default());
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = PlayMode::AgainstAi;
    }
    let mut harness = harness(&view);
    for label in [
        "Distance field",
        "Uniform grid",
        "Unit IDs",
        "Targets",
        "Hit discs",
    ] {
        click(&mut harness, label);
    }
    assert_eq!(
        harness.state().out.debug_views,
        DebugViewChoices {
            distance_field: Some(TeamId(0)),
            uniform_grid: true,
            unit_ids: true,
            targets: true,
            hit_discs: true,
        }
    );
    click(&mut harness, "Team 1");
    assert_eq!(
        harness.state().out.debug_views.distance_field,
        Some(TeamId(1))
    );
    click(&mut harness, "Unit IDs");
    assert!(!harness.state().out.debug_views.unit_ids);
}

/// "though they are built from the same controls and work by keyboard":
/// Tab reaches a check box and Space checks it.
#[test]
fn section_13_7_the_panel_works_by_keyboard() {
    let view = menu();
    let mut harness = harness(&view);
    for _ in 0..10 {
        if focused_stop(&harness).is_some_and(|stop| stop.label == "Uniform grid") {
            break;
        }
        press(&mut harness, Modifiers::NONE, Key::Tab);
    }
    assert_eq!(
        focused_stop(&harness).map(|stop| stop.label),
        Some("Uniform grid".to_string())
    );
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert!(harness.state().out.debug_views.uniform_grid);
}

/// "In an online match only the overlay, the fault injection and the
/// verification texts work."
#[test]
fn section_13_7_in_an_online_match_no_debug_view_works() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = harness(&view);
    assert!(
        harness
            .query_by_label("The debug views do not work in an online match.")
            .is_some()
    );
    click(&mut harness, "Unit IDs");
    assert_eq!(harness.state().out.debug_views, DebugViewChoices::default());
}
