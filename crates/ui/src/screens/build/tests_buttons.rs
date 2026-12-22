//! Tests of the right and the middle button on the field of the Build
//! screen (SPECS.md section 10.5, "Controls" and "Grabbing"; section
//! 12.10, "Mouse"): a right click clears the selection, or puts grabbed
//! packs back; a middle click turns packs that are grabbed or dragged; a
//! drag with either still belongs to the camera. The module is a child of
//! `tests.rs` and uses its driver and helpers.

use super::*;

/// One event of a mouse button at `at`.
fn button(at: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Presses `with` at `from`, moves to `to` over several frames and lets
/// go there: a drag, as the camera is dragged.
fn drag_with(harness: &mut Harness<'_, Driver>, with: PointerButton, from: Pos2, to: Pos2) {
    harness.event(Event::PointerMoved(from));
    harness.event(button(from, with, true));
    harness.step();
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        harness.event(Event::PointerMoved(from + (to - from) * t));
        harness.step();
    }
    harness.event(button(to, with, false));
    harness.run_ok();
}

/// A harness with one Chaff pack of this round at (100, 300), selected.
fn with_a_pack_selected() -> (Harness<'static, Driver>, Pos2) {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    (harness, on_pack)
}

/// The same with the pack grabbed.
fn with_a_pack_grabbed() -> (Harness<'static, Driver>, Pos2) {
    let (mut harness, on_pack) = with_a_pack_selected();
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert!(grabbed(&harness).is_some());
    (harness, on_pack)
}

fn rotations(harness: &Harness<'_, Driver>) -> usize {
    edits(harness)
        .iter()
        .filter(|edit| matches!(edit, DraftEdit::Rotate { .. }))
        .count()
}

// ---------------------------------------------------------------------------
// The right click.
// ---------------------------------------------------------------------------

/// "Clear the selection: ... a right click anywhere on the field": on
/// empty ground.
#[test]
fn section_10_5_a_right_click_on_the_ground_clears_the_selection() {
    let (mut harness, _) = with_a_pack_selected();
    let empty = on_screen(&harness, 200.0, 1200.0);
    click_at(&mut harness, empty, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());
    assert!(edits(&harness).is_empty());
    // With nothing selected it does nothing.
    click_at(&mut harness, empty, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());
}

/// A right click on a pack clears the selection too: on the selected pack
/// itself, and on another, which it does not select.
#[test]
fn section_10_5_a_right_click_on_a_pack_clears_the_selection() {
    let (mut harness, on_pack) = with_a_pack_selected();
    click_at(&mut harness, on_pack, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());

    let strikers = on_screen(&harness, 300.0, 600.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    click_at(&mut harness, strikers, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());
    assert!(edits(&harness).is_empty());
    assert!(grabbed(&harness).is_none());
}

/// Selecting is no edit, so the right click clears the selection after
/// Lock in as well.
#[test]
fn section_10_5_a_right_click_clears_the_selection_after_lock_in() {
    let mut harness = started(|driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.stage = BuildStage::LockedIn;
    });
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    click_at(&mut harness, on_pack, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());
}

/// A drag with the right button is the camera's (section 10.12): it
/// clears nothing, selects nothing and draws no box.
#[test]
fn section_10_5_a_right_drag_does_not_clear_the_selection() {
    let (mut harness, _) = with_a_pack_selected();
    let from = on_screen(&harness, 200.0, 1200.0);
    let to = from + egui::vec2(120.0, -60.0);
    drag_with(&mut harness, PointerButton::Secondary, from, to);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(grabbed(&harness).is_none());
    assert!(edits(&harness).is_empty());
    // The same with the middle button.
    drag_with(&mut harness, PointerButton::Middle, from, to);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(edits(&harness).is_empty());
}

/// "Grabbing": a right click while packs are grabbed puts them back where
/// they were, as Escape does, and keeps the selection; nothing is sent.
#[test]
fn section_10_5_a_right_click_puts_grabbed_packs_back() {
    let (mut harness, _) = with_a_pack_grabbed();
    let free = on_screen(&harness, 130.0, 1300.0);
    hover(&mut harness, free);
    assert_eq!(grabbed(&harness).expect("grabbed").delta, point(30, 1000));
    click_at(&mut harness, free, PointerButton::Secondary, false);
    assert!(grabbed(&harness).is_none());
    assert!(edits(&harness).is_empty());
    assert_eq!(selection(&harness), vec![FIRST_NEW], "the selection stays");
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(100, 300)
    );
    // The next right click clears the selection.
    click_at(&mut harness, free, PointerButton::Secondary, false);
    assert!(selection(&harness).is_empty());
}

/// While packs are grabbed a drag with the right button still drags the
/// camera, and the packs stay grabbed.
#[test]
fn section_10_5_a_right_drag_leaves_grabbed_packs_grabbed() {
    let (mut harness, _) = with_a_pack_grabbed();
    let from = on_screen(&harness, 130.0, 1300.0);
    let to = from + egui::vec2(90.0, 40.0);
    drag_with(&mut harness, PointerButton::Secondary, from, to);
    assert!(grabbed(&harness).is_some());
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(edits(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// The middle click.
// ---------------------------------------------------------------------------

/// "Grabbing": a middle click while packs are grabbed turns them, as
/// `build.rotate` does then; they stay grabbed.
#[test]
fn section_10_5_a_middle_click_turns_grabbed_packs() {
    let (mut harness, _) = with_a_pack_grabbed();
    let free = on_screen(&harness, 130.0, 1300.0);
    hover(&mut harness, free);
    click_at(&mut harness, free, PointerButton::Middle, false);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Rotate {
            packs: vec![FIRST_NEW]
        }]
    );
    assert!(grabbed(&harness).is_some(), "still grabbed");
    // The key does the same.
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(rotations(&harness), 2);
    assert!(grabbed(&harness).is_some());
}

/// A drag with the middle button while packs are grabbed is the camera's:
/// nothing is turned.
#[test]
fn section_10_5_a_middle_drag_does_not_turn_grabbed_packs() {
    let (mut harness, _) = with_a_pack_grabbed();
    let from = on_screen(&harness, 130.0, 1300.0);
    let to = from + egui::vec2(90.0, 40.0);
    drag_with(&mut harness, PointerButton::Middle, from, to);
    assert!(edits(&harness).is_empty());
    assert!(grabbed(&harness).is_some());
}

/// With nothing grabbed or dragged a middle click does nothing, on a
/// selected pack or on the ground.
#[test]
fn section_10_5_a_middle_click_alone_does_nothing() {
    let (mut harness, on_pack) = with_a_pack_selected();
    click_at(&mut harness, on_pack, PointerButton::Middle, false);
    let empty = on_screen(&harness, 200.0, 1200.0);
    click_at(&mut harness, empty, PointerButton::Middle, false);
    assert!(edits(&harness).is_empty());
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(grabbed(&harness).is_none());
}

/// Starts a drag of the pack at `from` with the left button and holds it
/// at `to`.
fn hold_drag(harness: &mut Harness<'_, Driver>, from: Pos2, to: Pos2) {
    harness.event(Event::PointerMoved(from));
    harness.event(button(from, PointerButton::Primary, true));
    harness.step();
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        harness.event(Event::PointerMoved(from + (to - from) * t));
        harness.step();
    }
    assert!(grabbed(harness).is_some(), "a drag is under way");
}

/// A middle click while packs are dragged with the left button held turns
/// them, as `build.rotate` does then; the drag goes on, follows the
/// cursor, and the release drops the packs as one move.
#[test]
fn section_10_5_a_middle_click_turns_dragged_packs() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let from = on_screen(&harness, 100.0, 300.0);
    let to = on_screen(&harness, 130.0, 1300.0);
    hold_drag(&mut harness, from, to);
    for pressed in [true, false] {
        harness.event(button(to, PointerButton::Middle, pressed));
    }
    harness.step();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Rotate {
            packs: vec![FIRST_NEW]
        }]
    );
    let preview = grabbed(&harness).expect("the drag goes on");
    assert_eq!(preview.delta, point(30, 1000));
    // It still follows the cursor, and is dropped where the left button
    // is let go.
    let on = on_screen(&harness, 150.0, 1300.0);
    harness.event(Event::PointerMoved(on));
    harness.step();
    assert_eq!(grabbed(&harness).expect("dragged").delta, point(50, 1000));
    harness.event(button(on, PointerButton::Primary, false));
    harness.run_ok();
    assert!(grabbed(&harness).is_none());
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Move {
            packs: vec![FIRST_NEW],
            delta: point(50, 1000),
        })
    );
}

/// `build.rotate` turns packs that are dragged with the button held, as
/// it turns grabbed ones.
#[test]
fn section_10_5_the_rotate_key_turns_dragged_packs() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let from = on_screen(&harness, 100.0, 300.0);
    let to = on_screen(&harness, 130.0, 1300.0);
    hold_drag(&mut harness, from, to);
    harness.state_mut().actions = vec![Action::BuildRotate];
    harness.step();
    assert_eq!(rotations(&harness), 1);
    assert!(grabbed(&harness).is_some(), "the drag goes on");
    harness.event(button(to, PointerButton::Primary, false));
    harness.run_ok();
    assert_eq!(edits(&harness).len(), 2, "the turn, then the move");
}

/// A press of the right or the middle button that becomes a drag of the
/// camera while packs are dragged with the left button held neither turns
/// them nor ends their drag: it lasts until the left button is let go.
#[test]
fn section_10_5_a_drag_of_the_camera_does_not_end_a_drag_of_packs() {
    for with in [PointerButton::Middle, PointerButton::Secondary] {
        let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
        let from = on_screen(&harness, 100.0, 300.0);
        let to = on_screen(&harness, 130.0, 1300.0);
        hold_drag(&mut harness, from, to);
        // The camera's button goes down, the cursor moves on, it goes up.
        harness.event(button(to, with, true));
        harness.step();
        let further = to + egui::vec2(60.0, 0.0);
        for step in 1..=3 {
            harness.event(Event::PointerMoved(
                to + egui::vec2(20.0 * step as f32, 0.0),
            ));
            harness.step();
        }
        harness.event(button(further, with, false));
        harness.step();
        assert!(edits(&harness).is_empty(), "{with:?}: nothing is turned");
        assert!(grabbed(&harness).is_some(), "{with:?}: still dragged");
        harness.event(button(further, PointerButton::Primary, false));
        harness.run_ok();
        assert!(grabbed(&harness).is_none(), "{with:?}");
        assert_eq!(edits(&harness).len(), 1, "{with:?}: one move");
        assert!(matches!(edits(&harness)[0], DraftEdit::Move { .. }));
    }
}

/// Section 10.5: the left release places grabbed packs when it ends a left
/// drag on the field, also when a middle click turned them meanwhile.
#[test]
fn section_10_5_a_left_drag_places_grabbed_packs_after_a_middle_click() {
    let (mut harness, on_pack) = with_a_pack_selected();
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert!(grabbed(&harness).is_some());
    let to = on_screen(&harness, 130.0, 1300.0);
    harness.event(Event::PointerMoved(to - egui::vec2(40.0, 0.0)));
    harness.step();
    harness.event(button(
        to - egui::vec2(40.0, 0.0),
        PointerButton::Primary,
        true,
    ));
    harness.step();
    harness.event(Event::PointerMoved(to));
    harness.step();
    for pressed in [true, false] {
        harness.event(button(to, PointerButton::Middle, pressed));
        harness.step();
    }
    assert!(grabbed(&harness).is_some(), "still held");
    harness.event(button(to, PointerButton::Primary, false));
    harness.run_ok();
    assert!(grabbed(&harness).is_none(), "placed");
}

/// Section 10.5: when the window loses the focus during a held drag the
/// drag is dropped and nothing moves: the release may never be seen.
#[test]
fn section_10_5_a_held_drag_is_dropped_with_the_windows_focus() {
    let (mut harness, on_pack) = with_a_pack_selected();
    let sent = harness.state().commands.len();
    let to = on_screen(&harness, 130.0, 1300.0);
    harness.event(Event::PointerMoved(on_pack));
    harness.event(button(on_pack, PointerButton::Primary, true));
    harness.step();
    harness.event(Event::PointerMoved(to));
    harness.step();
    harness.step();
    assert!(harness.state().out.world.drag.is_some());
    harness.event(Event::WindowFocused(false));
    harness.step();
    harness.event(Event::WindowFocused(true));
    harness.event(Event::PointerMoved(on_pack));
    harness.step();
    harness.step();
    assert!(harness.state().out.world.drag.is_none());
    assert_eq!(harness.state().commands.len(), sent, "no move is sent");
}
