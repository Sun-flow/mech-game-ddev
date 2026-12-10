//! Tests of the theme against SPECS.md sections 10.13, 11 and 12.12.

use egui::{Color32, TextStyle};
use render::look::Rgb;

use super::*;
use crate::base::access::{MIN_TARGET_POINTS, TEXT_CONTRAST, contrast_ratio};
use crate::base::scale::MATCH_BAR_HEIGHT_POINTS;

fn rgb(colour: Color32) -> Rgb {
    Rgb {
        r: colour.r(),
        g: colour.g(),
        b: colour.b(),
    }
}

/// Section 10.13: "Body text is 16 points, small text 13, headings 22; the
/// interface uses the interface library's built-in fonts."
#[test]
fn section_10_13_the_type_sizes() {
    assert_eq!(BODY_POINTS, 16.0);
    assert_eq!(SMALL_POINTS, 13.0);
    assert_eq!(HEADING_POINTS, 22.0);
    let style = style();
    let size = |text_style: TextStyle| style.text_styles[&text_style].size;
    assert_eq!(size(TextStyle::Body), 16.0);
    assert_eq!(size(TextStyle::Button), 16.0);
    assert_eq!(size(TextStyle::Monospace), 16.0);
    assert_eq!(size(TextStyle::Small), 13.0);
    assert_eq!(size(TextStyle::Heading), 22.0);
    assert_eq!(
        style.text_styles[&TextStyle::Monospace].family,
        egui::FontFamily::Monospace
    );
}

/// Section 12.12: the library's widgets are drawn in the table's colours: a
/// panel, raised controls, the text, muted text, the accent and the warning
/// colour; selected text and selected controls are the accent fill with the
/// text on the accent.
#[test]
fn section_12_12_the_widgets_take_the_tables_colours() {
    let visuals = style().visuals;
    assert_eq!(visuals.panel_fill, colour(COLOURS.panel));
    assert_eq!(visuals.window_fill, colour(COLOURS.panel));
    assert_eq!(visuals.text_color(), colour(COLOURS.text));
    assert_eq!(visuals.weak_text_color(), colour(COLOURS.muted_text));
    assert_eq!(visuals.hyperlink_color, colour(COLOURS.accent));
    assert_eq!(visuals.warn_fg_color, colour(COLOURS.warning));
    assert_eq!(visuals.error_fg_color, colour(COLOURS.warning));
    assert_eq!(visuals.selection.bg_fill, colour(COLOURS.accent));
    assert_eq!(
        visuals.selection.stroke.color,
        colour(COLOURS.text_on_accent)
    );
    assert_eq!(visuals.text_edit_bg_color(), colour(COLOURS.background));
    for state in [
        &visuals.widgets.inactive,
        &visuals.widgets.hovered,
        &visuals.widgets.active,
        &visuals.widgets.open,
    ] {
        assert_eq!(state.weak_bg_fill, colour(COLOURS.raised));
        assert_eq!(state.bg_fill, colour(COLOURS.raised));
        assert_eq!(state.fg_stroke.color, colour(COLOURS.text));
    }
}

/// R11.3: every text colour the library draws a widget's label in has 4.5 :
/// 1 on the fill behind it, in every state of the widget; and a text field's
/// text on its sunk background.
#[test]
fn r11_3_the_text_of_every_widget_state_passes() {
    let visuals = style().visuals;
    let widgets = &visuals.widgets;
    let pairs = [
        (
            "label on a panel",
            widgets.noninteractive.fg_stroke.color,
            visuals.panel_fill,
        ),
        (
            "button at rest",
            widgets.inactive.fg_stroke.color,
            widgets.inactive.weak_bg_fill,
        ),
        (
            "button hovered",
            widgets.hovered.fg_stroke.color,
            widgets.hovered.weak_bg_fill,
        ),
        (
            "button pressed or focused",
            widgets.active.fg_stroke.color,
            widgets.active.weak_bg_fill,
        ),
        (
            "menu open",
            widgets.open.fg_stroke.color,
            widgets.open.weak_bg_fill,
        ),
        (
            "selected",
            visuals.selection.stroke.color,
            visuals.selection.bg_fill,
        ),
        (
            "text field",
            visuals.text_color(),
            visuals.text_edit_bg_color(),
        ),
        (
            "muted text on a panel",
            visuals.weak_text_color(),
            visuals.panel_fill,
        ),
        (
            "a link on a panel",
            visuals.hyperlink_color,
            visuals.panel_fill,
        ),
    ];
    for (what, text, fill) in pairs {
        let ratio = contrast_ratio(rgb(text), rgb(fill));
        assert!(ratio >= TEXT_CONTRAST, "{what}: {ratio:.2} : 1");
    }
}

/// A control is at least the smallest target, and fits inside the one-line
/// bars of a match screen (section 10.1, "Bars": 40 points).
#[test]
fn a_control_is_a_target_and_fits_a_bar() {
    let spacing = style().spacing;
    assert!(spacing.interact_size.y >= MIN_TARGET_POINTS);
    const { assert!(CONTROL_HEIGHT_POINTS <= MATCH_BAR_HEIGHT_POINTS) };
    assert_eq!(spacing.item_spacing, egui::vec2(8.0, 8.0));
}

/// A label is text, not a stop.
#[test]
fn a_label_is_not_selectable() {
    assert!(!style().interaction.selectable_labels);
}

/// Setting the theme on a context puts it in both of the library's styles
/// and chooses the dark one, so the system's theme changes nothing.
#[test]
fn the_theme_is_set_on_the_context() {
    let ctx = egui::Context::default();
    assert!(!is_applied(&ctx));
    apply(&ctx);
    assert!(is_applied(&ctx));
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let style = ctx.style_of(theme);
        assert_eq!(style.visuals.panel_fill, colour(COLOURS.panel), "{theme:?}");
        assert_eq!(style.text_styles[&TextStyle::Body].size, BODY_POINTS);
    }
    assert_eq!(ctx.theme(), egui::Theme::Dark);
}

/// The colour conversion keeps every channel.
#[test]
fn a_table_colour_converts_exactly() {
    assert_eq!(
        colour(Rgb::hex(0xFFD23F)),
        Color32::from_rgb(0xFF, 0xD2, 0x3F)
    );
}

/// Section 10.1, "Disabled controls" (Q107): the theme draws a disabled
/// control whole at 50% opacity, so every screen gets it from the theme;
/// a screen that disables a control does not fade it again.
#[test]
fn section_10_1_a_disabled_control_is_drawn_at_half_opacity() {
    assert_eq!(DISABLED_OPACITY, 0.5);
    assert_eq!(style().visuals.disabled_alpha, DISABLED_OPACITY);
    let ctx = egui::Context::default();
    apply(&ctx);
    let mut faded = None;
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.add_enabled_ui(false, |ui| {
            let painter = ui.painter();
            faded = Some(painter.opacity());
        });
    });
    output.textures_delta.clear();
    assert_eq!(faded, Some(DISABLED_OPACITY));
}
