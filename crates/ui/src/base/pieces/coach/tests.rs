//! Tests of the coach's own parts (SPECS.md section 10.17). The panel and
//! the steps are tested on the screens: `screens/build/tests_coach.rs` and
//! `base/router/tests_coach.rs`.

use egui::Rect;

use super::*;

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom))
}

/// "The steps": twelve, in the table's order; only the button ends steps
/// 1 and 12, where it reads "Next"; steps 7 and 12 have no highlight.
#[test]
fn section_10_17_the_step_table() {
    assert_eq!(STEPS, 12);
    let next: Vec<usize> = (1..=STEPS).filter(|step| TABLE[step - 1].next).collect();
    assert_eq!(next, [1, 12]);
    let no_highlight: Vec<usize> = (1..=STEPS)
        .filter(|step| TABLE[step - 1].target.is_none())
        .collect();
    assert_eq!(no_highlight, [7, 12]);
    let screens: Vec<Screen> = TABLE.iter().map(|step| step.screen).collect();
    assert_eq!(screens[..6], [Screen::Build; 6]);
    assert_eq!(screens[6..8], [Screen::Battle, Screen::RoundResult]);
    assert_eq!(screens[8..], [Screen::Build; 4]);
    let rounds: Vec<u32> = TABLE.iter().map(|step| step.from_round).collect();
    assert_eq!(rounds, [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 3]);
    // "Only steps 3, 6, 7, 8 and 11 end with their screen."
    let with_screen: Vec<usize> = (1..=STEPS)
        .filter(|step| TABLE[step - 1].ends_with_screen)
        .collect();
    assert_eq!(with_screen, [3, 6, 7, 8, 11]);
    // The targets are all different: one control or area for each step
    // that has a highlight.
    let targets: Vec<Target> = TABLE.iter().filter_map(|step| step.target).collect();
    assert_eq!(targets.len(), 10);
    let different: std::collections::HashSet<Target> = targets.iter().copied().collect();
    assert_eq!(different.len(), targets.len(), "{targets:?}");
}

/// "The info box is drawn over the coach where a small window makes them
/// meet": there the pointer is the box's, so a control of the panel keeps
/// only the part the box leaves free.
#[test]
fn section_10_17_the_info_box_takes_the_pointer_where_it_covers_the_panel() {
    let button = rect(100.0, 100.0, 200.0, 132.0);
    assert_eq!(uncovered(button, None), Some(button));
    let apart = rect(300.0, 300.0, 600.0, 600.0);
    assert_eq!(uncovered(button, Some(apart)), Some(button));
    // The box covers the button's right part.
    let right = rect(160.0, 50.0, 460.0, 400.0);
    assert_eq!(
        uncovered(button, Some(right)),
        Some(rect(100.0, 100.0, 160.0, 132.0))
    );
    // The box covers its lower part.
    let lower = rect(50.0, 120.0, 460.0, 400.0);
    assert_eq!(
        uncovered(button, Some(lower)),
        Some(rect(100.0, 100.0, 200.0, 120.0))
    );
    // The box covers its lower right corner: the larger free part.
    let corner = rect(190.0, 110.0, 460.0, 400.0);
    assert_eq!(
        uncovered(button, Some(corner)),
        Some(rect(100.0, 100.0, 190.0, 132.0))
    );
    // The box covers all of it.
    let all = rect(50.0, 50.0, 460.0, 400.0);
    assert_eq!(uncovered(button, Some(all)), None);
}

/// The arena view the frame's output holds, in logical pixels, is read
/// back in points at the interface scale.
#[test]
fn the_arena_view_in_points() {
    let view = camera::ViewRect {
        x: 420.0,
        y: 60.0,
        width: 1500.0,
        height: 900.0,
    };
    assert_eq!(
        points_rect(view, 1.5),
        Rect::from_min_size(egui::pos2(280.0, 40.0), egui::vec2(1000.0, 600.0))
    );
    assert_eq!(points_rect(view, 0.0).min, egui::pos2(420.0, 60.0));
}

/// Step 4's second ending counts a card of the info box only while step 4
/// shows with nothing open over the screen: at another step, under a menu,
/// a dialog or the guide, and outside the tutorial, the note does nothing.
#[test]
fn section_10_17_a_stat_card_counts_only_while_step_4_shows() {
    let noted = |shared: Option<Shared>| {
        let ctx = Context::default();
        if let Some(shared) = shared {
            ctx.data_mut(|data| data.insert_temp(shared_id(), shared));
        }
        note_stat_card(&ctx);
        stat_card_shown(&ctx)
    };
    let showing = |step: usize, covered: bool| Shared {
        step: Some(step),
        covered,
        ..Shared::default()
    };
    assert!(noted(Some(showing(3, false))), "step 4 shows");
    assert!(!noted(Some(showing(3, true))), "something is open over it");
    assert!(!noted(Some(showing(2, false))), "step 3");
    assert!(!noted(Some(showing(4, false))), "step 5");
    assert!(!noted(Some(Shared::default())), "no step shows");
    assert!(!noted(None), "outside the tutorial");
}
