//! Tests of scale and layout against SPECS.md sections 10.12, 10.13 and
//! 12.11.

use super::*;

/// Section 10.13: "the interface scale setting, which runs from 75% to
/// 150%" (A156); section 12.11: in steps of 1% (Q118), so "every scale" of 10.13
/// and R11.8 is every whole per cent.
#[test]
fn section_10_13_the_scales_run_from_75_to_150_in_steps_of_1() {
    let scales: Vec<u32> = every_scale().collect();
    assert_eq!(scales.first(), Some(&75));
    assert_eq!(scales.last(), Some(&150));
    assert_eq!(scales.len(), 76);
    assert!(scales.windows(2).all(|pair| pair[1] - pair[0] == 1));
}

/// Section 10.13: "One point is one logical pixel ... times the interface
/// scale setting".
#[test]
fn section_10_13_a_point_is_a_logical_pixel_times_the_scale() {
    assert_eq!(zoom(100), 1.0);
    assert_eq!(zoom(75), 0.75);
    assert_eq!(zoom(150), 1.5);
    assert_eq!(zoom(125), 1.25);
    // Section 12.11: a value outside the range is clamped.
    assert_eq!(zoom(50), 0.75);
    assert_eq!(zoom(200), 1.5);
}

/// Section 10.13: a window of 1,280 x 720 logical pixels and larger; at
/// 150% that is about 853 x 480 points to lay out in, at 75% about 1,707 x 960.
#[test]
fn section_10_13_the_smallest_window_in_points() {
    assert_eq!(SMALLEST_WINDOW, egui::vec2(1280.0, 720.0));
    let at_150 = window_in_points(SMALLEST_WINDOW, 150);
    assert!((at_150.x - 853.333).abs() < 0.01);
    assert!((at_150.y - 480.0).abs() < 0.01);
    assert_eq!(
        window_in_points(SMALLEST_WINDOW, 100),
        egui::vec2(1280.0, 720.0)
    );
    let at_75 = window_in_points(SMALLEST_WINDOW, 75);
    assert!((at_75.x - 1_706.667).abs() < 0.01);
    assert!((at_75.y - 960.0).abs() < 0.01);
}

/// Section 10.12: the camera's view is in logical pixels; the interface
/// lays out in points. At 150% a rectangle from (10, 40) of 600 x 300 points
/// is from (15, 60) and 900 x 450 logical pixels, and back.
#[test]
fn section_10_12_the_arena_view_is_handed_out_in_logical_pixels() {
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 40.0), egui::vec2(600.0, 300.0));
    let view = view_rect(rect, 1.5);
    assert_eq!(
        view,
        camera::ViewRect {
            x: 15.0,
            y: 60.0,
            width: 900.0,
            height: 450.0,
        }
    );
    // An empty rectangle stays empty, never negative.
    let nothing = egui::Rect::NOTHING;
    let view = view_rect(nothing, 1.0);
    assert_eq!((view.width, view.height), (0.0, 0.0));
}

/// Section 10.13: "panels may become narrower but never overlap". Two
/// panels of 300 and 400 points in 1,280 with 400 kept free fit as they
/// are; in 640 with 240 kept free they share the 400 left in the same
/// proportion, 3 : 4.
#[test]
fn section_10_13_docked_panels_narrow_and_never_overlap() {
    assert_eq!(docked_widths(1280.0, [300.0, 400.0], 400.0), [300.0, 400.0]);
    let narrowed = docked_widths(640.0, [300.0, 400.0], 240.0);
    assert!((narrowed[0] - 171.428_57).abs() < 0.001);
    assert!((narrowed[1] - 228.571_43).abs() < 0.001);
    assert!((narrowed[0] + narrowed[1] - 400.0).abs() < 0.001);
    // Nothing left: the panels have no width, and none is negative.
    assert_eq!(docked_widths(100.0, [300.0, 400.0], 200.0), [0.0, 0.0]);
    assert_eq!(docked_widths(100.0, [-5.0], 0.0), [0.0]);
}

/// Setting the scale on the context is its zoom factor, from the next
/// frame on.
#[test]
fn the_scale_is_set_on_the_context_as_its_zoom_factor() {
    let ctx = egui::Context::default();
    apply(&ctx, 150);
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .drop_without_applying_deltas();
    assert_eq!(ctx.zoom_factor(), 1.5);
    apply(&ctx, 150);
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .drop_without_applying_deltas();
    assert_eq!(ctx.zoom_factor(), 1.5);
}
