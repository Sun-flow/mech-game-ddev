//! Tests of focus and the keyboard rules against SPECS.md sections 10.1 and
//! 11, on the interface library's test harness.

use egui::{Key, Modifiers, Sense, Shape};

use super::*;
use crate::base::access::harness::{
    Fixture, focused_label, focused_stop, menu_view, press, screen_harness, tab_cycle,
};
use crate::base::context::ScreenContext;
use crate::base::scale::SMALLEST_WINDOW;

/// The view of a session at the main menu: enough for a screen made of
/// plain buttons.
/// Three buttons in reading order.
fn three_buttons(context: &mut ScreenContext<'_, '_>, _state: &mut ()) {
    egui::CentralPanel::default().show(context.ui, |ui| {
        let _ = ui.button("First");
        let _ = ui.button("Second");
        let _ = ui.button("Third");
    });
}

/// R11.2: the ring is one pixel away from the control and 2 wide, so it
/// covers 1 to 3 points outside it.
#[test]
fn r11_2_the_ring_is_one_point_away_and_two_wide() {
    let control = Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 32.0));
    assert_eq!(ring_rect(control), control.expand(1.0));
    assert_eq!(RING_WIDTH_POINTS, 2.0);
    assert_eq!(RING_GAP_POINTS, 1.0);
}

/// Section 10.1, "Focus": "When a screen opens, focus is on its first
/// control unless stated."
#[test]
fn section_10_1_a_screen_opens_with_focus_on_its_first_control() {
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        three_buttons,
    );
    let focused = focused_stop(&harness).map(|stop| stop.label);
    assert_eq!(focused.as_deref(), Some("First"));
}

/// Section 10.1, "Keyboard": Tab moves focus to the next stop in reading
/// order and, after the last, back to the first; Shift+Tab moves back.
#[test]
fn section_10_1_tab_and_shift_tab_move_in_reading_order() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        three_buttons,
    );
    let order: Vec<String> = tab_cycle(&mut harness)
        .expect("a sound cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect();
    assert_eq!(order, ["First", "Second", "Third"]);
    assert_eq!(
        focused_stop(&harness).map(|stop| stop.label).as_deref(),
        Some("First")
    );
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(
        focused_stop(&harness).map(|stop| stop.label).as_deref(),
        Some("Third")
    );
}

/// Section 12.10: "The Battle screen opens with no control focused": a
/// screen that says so starts on nothing.
#[test]
fn section_12_10_a_screen_can_open_with_nothing_focused() {
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        |context: &mut ScreenContext<'_, '_>, state: &mut ()| {
            if context.opened {
                start_on_nothing(context.egui);
            }
            three_buttons(context, state);
        },
    );
    assert_eq!(focused_stop(&harness), None);
}

/// Section 10.1 (W2), R11.2: the focused control has a 2-point ring in the
/// focus colour, one point outside it.
#[test]
fn r11_2_the_focused_control_has_the_ring() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        three_buttons,
    );
    set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
    let button = focused_stop(&harness)
        .expect("the first button has focus")
        .rect;
    let ring = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.stroke.color == colour(COLOURS.focus_ring) => {
                Some(rect.clone())
            }
            _ => None,
        });
    let ring = ring.expect("a ring is painted");
    assert_eq!(ring.stroke.width, 2.0);
    assert_eq!(ring.stroke_kind, StrokeKind::Outside);
    assert!((ring.rect.min - ring_rect(button).min).length() < 0.01);
    assert!((ring.rect.max - ring_rect(button).max).length() < 0.01);
}

/// An icon button named by its tooltip, as the Mute button is.
fn icon_button(context: &mut ScreenContext<'_, '_>, _state: &mut ()) {
    egui::CentralPanel::default().show(context.ui, |ui| {
        let (_, response) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
        let _ = tooltip(response, "Mute Halcyon");
    });
}

/// Section 10.1 (W7), R11.7: a control named by a tooltip shows it when it
/// has keyboard focus, and the tooltip names it (R11.8 c).
#[test]
fn r11_7_a_tooltip_shows_on_keyboard_focus_and_names_the_control() {
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        icon_button,
    );
    let focused = focused_stop(&harness).map(|stop| stop.label);
    assert_eq!(focused.as_deref(), Some("Mute Halcyon"));
    assert!(harness.unnamed_widgets().is_empty());
    assert!(
        harness.ctx.memory(|memory| memory
            .layer_ids()
            .any(|layer| layer.order == egui::Order::Tooltip && memory.areas().is_visible(&layer))),
        "the tooltip is showing"
    );
}

/// A row of four items in a group, then a button.
#[derive(Debug, Default)]
struct Row {
    group: Group,
}

fn group_row(context: &mut ScreenContext<'_, '_>, row: &mut Row) {
    egui::CentralPanel::default().show(context.ui, |ui| {
        ui.horizontal(|ui| {
            for (index, name) in ["A", "B", "C", "D"].into_iter().enumerate() {
                row.group
                    .item(ui, index, 4, GroupAxis::Horizontal, |ui, sense| {
                        ui.add(egui::Button::new(name).sense(sense))
                    });
            }
        });
        let _ = ui.button("After");
    });
}

/// Section 10.1, "Keyboard": a group is one stop; inside it the arrow keys
/// move between its items, and Tab leaves it. Coming back with Shift+Tab
/// lands on the item that was current.
#[test]
fn section_10_1_a_group_is_one_stop_and_the_arrows_move_inside_it() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Row::default(),
        group_row,
    );
    let stops: Vec<String> = tab_cycle(&mut harness)
        .expect("a sound cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect();
    assert_eq!(stops, ["A", "After"]);

    assert_eq!(focused_label(&harness).as_deref(), Some("A"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("B"));
    for _ in 0..3 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("D"),
        "the last item holds"
    );
    assert_eq!(harness.state().state.group.current(), 3);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("After"));
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("D"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("C"));
    // The Up and Down keys belong to a vertical group; here they do nothing
    // to the group.
    assert_eq!(harness.state().state.group.current(), 2);
}

/// A click on an item makes it current.
#[test]
fn section_10_1_a_click_makes_an_item_current() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Row::default(),
        group_row,
    );
    use egui_kittest::kittest::Queryable;
    harness.get_by_label("C").click();
    harness.run_ok();
    assert_eq!(harness.state().state.group.current(), 2);
    assert_eq!(focused_label(&harness).as_deref(), Some("C"));
}

/// Section 10.1: Escape is taken by the first that uses it; what is drawn
/// after does not see it.
#[test]
fn section_10_1_a_press_of_escape_is_taken_once() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Vec::new(),
        |context: &mut ScreenContext<'_, '_>, seen: &mut Vec<(bool, bool, bool)>| {
            let pressed = escape_pressed(context.egui);
            let first = take_escape(context.egui);
            let second = take_escape(context.egui);
            if pressed || first || second {
                seen.push((pressed, first, second));
            }
        },
    );
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(harness.state().state, [(true, true, false)]);
}

/// R11.6: focus goes back to the control that opened what closed; with no
/// such control, focus is cleared.
#[test]
fn r11_6_focus_returns_to_the_opener() {
    let ctx = egui::Context::default();
    let opener = Id::unique("opener");
    restore(&ctx, Some(opener));
    assert_eq!(focused(&ctx), Some(opener));
    restore(&ctx, None);
    assert_eq!(focused(&ctx), None);
}

/// The shapes of the focus ring a frame painted.
fn ring_shapes<S>(harness: &egui_kittest::Harness<'_, S>) -> usize {
    harness
        .output()
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape,
                Shape::Rect(rect) if rect.stroke.color == colour(COLOURS.focus_ring))
        })
        .count()
}

/// Section 10.1, "Focus" (A155): focus starts on the first control, but
/// its ring waits until the keyboard is in use.
#[test]
fn a155_the_ring_waits_for_the_keyboard() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        three_buttons,
    );
    assert!(focused_stop(&harness).is_some(), "focus starts as before");
    assert_eq!(ring_shapes(&harness), 0);
    set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
    assert_eq!(ring_shapes(&harness), 1);
}

/// Section 10.1, "Focus" (A155): which presses put the keyboard in use and
/// which take it out.
#[test]
fn a155_what_puts_the_keyboard_in_use() {
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let click = egui::Event::PointerButton {
        pos: egui::pos2(1.0, 1.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    };
    // Tab, anywhere, with or without focus.
    assert!(keyboard_in_use_after(false, &[key(Key::Tab)], false, true));
    // Arrows and Enter on a focused control, outside the match screens.
    assert!(keyboard_in_use_after(
        false,
        &[key(Key::ArrowDown)],
        true,
        false
    ));
    assert!(keyboard_in_use_after(
        false,
        &[key(Key::Enter)],
        true,
        false
    ));
    // Not with nothing focused, and not on Build, Battle and Result, where
    // the arrow keys pan.
    assert!(!keyboard_in_use_after(
        false,
        &[key(Key::ArrowDown)],
        false,
        false
    ));
    assert!(!keyboard_in_use_after(
        false,
        &[key(Key::ArrowLeft)],
        true,
        true
    ));
    assert!(!keyboard_in_use_after(
        false,
        &[key(Key::Enter)],
        true,
        true
    ));
    // Other keys change nothing.
    assert!(!keyboard_in_use_after(
        false,
        &[key(Key::Space)],
        true,
        false
    ));
    assert!(keyboard_in_use_after(true, &[key(Key::Space)], true, false));
    // A mouse button press ends it; the last event wins.
    assert!(!keyboard_in_use_after(
        true,
        std::slice::from_ref(&click),
        true,
        false
    ));
    assert!(keyboard_in_use_after(
        false,
        &[click, key(Key::Tab)],
        true,
        false
    ));
}
