//! Tests of the coach's own parts (SPECS.md section 10.17). The panel and
//! the steps are tested on the screens: `screens/build/tests_coach.rs` and
//! `base/router/tests_coach.rs`.

use egui::Rect;

use super::*;

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom))
}

/// "The steps": fifteen, in the table's order; only the button ends steps
/// 1, 7 and 15, where it reads "Next"; steps 2, 7, 9 and 15 have no
/// highlight.
#[test]
fn section_10_17_the_step_table() {
    assert_eq!(STEPS, 15);
    let next: Vec<usize> = (1..=STEPS).filter(|step| TABLE[step - 1].next).collect();
    assert_eq!(next, [1, 7, 15]);
    let no_highlight: Vec<usize> = (1..=STEPS)
        .filter(|step| TABLE[step - 1].target.is_none())
        .collect();
    assert_eq!(no_highlight, [2, 7, 9, 15]);
    let screens: Vec<Screen> = TABLE.iter().map(|step| step.screen).collect();
    assert_eq!(screens[..8], [Screen::Build; 8]);
    assert_eq!(screens[8..10], [Screen::Battle, Screen::RoundResult]);
    assert_eq!(screens[10..], [Screen::Build; 5]);
    let rounds: Vec<u32> = TABLE.iter().map(|step| step.from_round).collect();
    assert_eq!(rounds, [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3]);
    // "Only steps 4, 5, 8, 9, 10 and 14 end with their screen."
    let with_screen: Vec<usize> = (1..=STEPS)
        .filter(|step| TABLE[step - 1].ends_with_screen)
        .collect();
    assert_eq!(with_screen, [4, 5, 8, 9, 10, 14]);
    // Steps 4, 5 and 12 point at the player's own zone; every other
    // highlight is on a control or area of its own.
    let zone: Vec<usize> = (1..=STEPS)
        .filter(|step| TABLE[step - 1].target == Some(Target::DeployZone))
        .collect();
    assert_eq!(zone, [4, 5, 12]);
    let others: Vec<Target> = TABLE
        .iter()
        .filter_map(|step| step.target)
        .filter(|target| *target != Target::DeployZone)
        .collect();
    let different: std::collections::HashSet<Target> = others.iter().copied().collect();
    assert_eq!(different.len(), others.len(), "{others:?}");
}

/// "Checklists": steps 2, 4 and 5 have rows, five, six and two; each row
/// has a text; only step 4's last two are optional; no deed stands in two
/// rows, so a row is ticked by its own deed alone.
#[test]
fn section_10_17_the_checklists() {
    let with_rows: Vec<(usize, usize)> = (1..=STEPS)
        .map(|step| (step, checklist(step - 1).0.len()))
        .filter(|(_, rows)| *rows > 0)
        .collect();
    assert_eq!(with_rows, [(2, 5), (4, 6), (5, 2)]);
    let mut deeds = std::collections::HashSet::new();
    for step in 0..STEPS {
        let (rows, texts) = checklist(step);
        assert_eq!(rows.len(), texts.len(), "step {}", step + 1);
        assert!(rows.len() <= ROWS_MOST);
        for row in rows {
            assert!(deeds.insert(row.deed), "{:?} twice", row.deed);
        }
    }
    let optional: Vec<Deed> = ROWS_PACKS
        .iter()
        .filter(|row| row.optional)
        .map(|row| row.deed)
        .collect();
    assert_eq!(optional, [Deed::PutBack, Deed::DragDrop]);
    assert!(
        ROWS_CAMERA
            .iter()
            .chain(&ROWS_SEVERAL)
            .all(|row| !row.optional)
    );
}

/// "Checklists": what the Build screen notes counts only while a step
/// shows with nothing open over the screen.
#[test]
fn section_10_17_a_deed_counts_only_while_a_step_shows_uncovered() {
    let noted = |shared: Option<Shared>| {
        let ctx = Context::default();
        if let Some(shared) = shared {
            ctx.data_mut(|data| data.insert_temp(shared_id(), shared));
        }
        note(&ctx, Deed::Select);
        read(&ctx, |shared| shared.deeds.clone()).unwrap_or_default()
    };
    let showing = |covered: bool| Shared {
        step: Some(STEP_PACKS),
        covered,
        ..Shared::default()
    };
    assert_eq!(noted(Some(showing(false))), [Deed::Select]);
    assert!(noted(Some(showing(true))).is_empty(), "covered");
    assert!(noted(Some(Shared::default())).is_empty(), "no step shows");
    assert!(noted(None).is_empty(), "outside the tutorial");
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

/// Step 6's second ending counts a card of the info box only while step 6
/// shows with nothing open over the screen: at another step, under a menu,
/// a dialog or the guide, and outside the tutorial, the note does nothing.
#[test]
fn section_10_17_a_stat_card_counts_only_while_step_6_shows() {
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
    assert!(noted(Some(showing(5, false))), "step 6 shows");
    assert!(!noted(Some(showing(5, true))), "something is open over it");
    assert!(!noted(Some(showing(4, false))), "step 5");
    assert!(!noted(Some(showing(6, false))), "step 7");
    assert!(!noted(Some(Shared::default())), "no step shows");
    assert!(!noted(None), "outside the tutorial");
}

/// "The range key": a white mark and a red one, each with its text. The
/// kinds named are the two of section 12.1 with a minimum range, in the
/// packs' order of section 12.2, and no other.
#[test]
fn section_10_17_the_range_key() {
    let rows: Vec<(RowMark, String)> = range_key()
        .into_iter()
        .map(|row| (row.mark, row.words))
        .collect();
    assert_eq!(
        rows,
        [
            (
                RowMark::Range,
                "White dashes: maximum range. Units can target anything within their range circle.".to_string()
            ),
            (
                RowMark::MinRange,
                "Red aura: minimum range. Units must flee from or ignore any enemy within it. Only Sniper and Artillery packs have one.".to_string()
            ),
        ]
    );
}

/// The list of names a text takes: one, two and three of them.
#[test]
fn a_list_in_words() {
    let list = |items: &[&str]| {
        let items: Vec<String> = items.iter().map(ToString::to_string).collect();
        and_list(&items)
    };
    assert_eq!(list(&[]), "");
    assert_eq!(list(&["Q"]), "Q");
    assert_eq!(list(&["Q", "E"]), "Q and E");
    assert_eq!(list(&["Q", "R", "E"]), "Q, R and E");
}
