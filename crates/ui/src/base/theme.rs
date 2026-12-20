//! The theme (SPECS.md sections 10.13, 11 and 12.12): the interface's
//! colours, type sizes and spacing, set on the interface library's context.
//!
//! The table of colours, [`COLOURS`], belongs to the interface: its values are
//! those of section 12.12, a test compares them, and a colour changes only
//! together with that section.
//!
//! The router sets the theme on the interface library's context with
//! [`apply`] whenever the context does not hold it yet, so a screen draws
//! with these colours and sizes without asking. A screen that paints by
//! hand takes its colours from [`COLOURS`] through [`colour`] and its sizes
//! from the constants here.

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle};
use render::look::Rgb;

/// The theme's colours: the table of section 12.12. Every pair used for
/// text or for a control passes the contrast rules of section 11; the
/// automated check computes them from this table (R11.8).
///
/// The world's own colours (the arena ground, walls, the deploy-zone line,
/// the death mark) are not here but in `render`'s look table. Where the
/// world is drawn in a colour of the theme (section 10.5: the mark of a
/// pack that can still be moved in the success colour, packs dragged over
/// an invalid spot in the warning colour), `game` hands `render` the colour from this table
/// with the frame.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Colours {
    /// The background: `#14171C`.
    pub background: Rgb,
    /// A panel: `#1E232B`.
    pub panel: Rgb,
    /// A raised control: `#2A313B`.
    pub raised: Rgb,
    /// Text: `#E8ECF1`.
    pub text: Rgb,
    /// Muted text: `#A9B4C2`.
    pub muted_text: Rgb,
    /// Accent (links, the primary button's fill, the invite code and its
    /// underline): `#5AB0FF`.
    pub accent: Rgb,
    /// The focus ring: `#FFD23F`.
    pub focus_ring: Rgb,
    /// Warning and error: `#FF8A80`.
    pub warning: Rgb,
    /// Success: `#7BD88F`.
    pub success: Rgb,
    /// Text on the accent fill: `#14171C`.
    pub text_on_accent: Rgb,
    /// The tier stripes of the shop (section 10.5), for tiers 1, 2 and 3:
    /// the muted text colour, the accent colour and `#E8B84A`.
    pub tier_stripes: [Rgb; 3],
}

impl Colours {
    /// The stripe of a shop item of `tier` (section 12.2: 1 to 3), or `None`
    /// for a number that is not a tier.
    pub fn tier_stripe(&self, tier: u32) -> Option<Rgb> {
        let index = usize::try_from(tier.checked_sub(1)?).ok()?;
        self.tier_stripes.get(index).copied()
    }
}

/// Muted text, which is also the stripe of tier 1.
const MUTED_TEXT: Rgb = Rgb::hex(0xA9B4C2);

/// The accent, which is also the stripe of tier 2.
const ACCENT: Rgb = Rgb::hex(0x5AB0FF);

/// The table of section 12.12.
pub const COLOURS: Colours = Colours {
    background: Rgb::hex(0x14171C),
    panel: Rgb::hex(0x1E232B),
    raised: Rgb::hex(0x2A313B),
    text: Rgb::hex(0xE8ECF1),
    muted_text: MUTED_TEXT,
    accent: ACCENT,
    focus_ring: Rgb::hex(0xFFD23F),
    warning: Rgb::hex(0xFF8A80),
    success: Rgb::hex(0x7BD88F),
    text_on_accent: Rgb::hex(0x14171C),
    tier_stripes: [MUTED_TEXT, ACCENT, Rgb::hex(0xE8B84A)],
};

/// Section 10.13: body text, in points.
pub(crate) const BODY_POINTS: f32 = 16.0;

/// Section 10.13: small text, in points.
pub(crate) const SMALL_POINTS: f32 = 13.0;

/// Section 10.13: headings, in points.
pub(crate) const HEADING_POINTS: f32 = 22.0;

/// The outline of a control on a panel: `#6B7686`. It is not in section
/// 12.12; the approved mockups add it ("a control outline colour, the wall
/// colour; 3.4 : 1 on a panel"), and a test checks it against the 3 : 1 a
/// control's boundary needs on the background and on a panel.
pub const CONTROL_OUTLINE: Rgb = Rgb::hex(0x6B7686);

/// A divider line between parts of a panel: `#3A424E`. Decoration only, as
/// the mockups use it: nothing is told apart by it, so it has no contrast
/// rule.
pub const DIVIDER: Rgb = Rgb::hex(0x3A424E);

/// The space between two neighbouring controls or lines, in points.
pub(crate) const ITEM_SPACING_POINTS: f32 = 8.0;

/// The space between a button's edge and its label, across and down, in
/// points.
pub(crate) const BUTTON_PADDING_POINTS: [f32; 2] = [12.0, 6.0];

/// The inner margin of a panel or a dialog, in points.
pub(crate) const PANEL_MARGIN_POINTS: f32 = 16.0;

/// The frame of a panel: the panel colour, the panel's corners and
/// [`PANEL_MARGIN_POINTS`] inside. A screen adds an outline or its own
/// margins where its panel has them.
pub(crate) fn panel_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .corner_radius(PANEL_CORNER_RADIUS_POINTS)
        .inner_margin(egui::Margin::same(PANEL_MARGIN_POINTS as i8))
}

/// Section 10.1, "Disabled controls" (Q107): a disabled control is drawn
/// whole at this opacity, with no colour of its own. The theme sets it on
/// the library's style, so a control a screen disables (with the library's
/// `add_enabled` or `disable`) is faded once, by the library; a screen that
/// paints a disabled control of its own outside a disabled region fades it
/// by this number, and never both.
pub(crate) const DISABLED_OPACITY: f32 = 0.5;

/// The height of a control (a button, a text field, a row of a list), in
/// points. With body text it leaves room inside a bar of
/// [`crate::base::scale::MATCH_BAR_HEIGHT_POINTS`].
pub(crate) const CONTROL_HEIGHT_POINTS: f32 = 32.0;

/// The rounding of a control's corners, in points.
pub(crate) const CORNER_RADIUS_POINTS: u8 = 4;

/// The rounding of a panel's or a dialog's corners, in points.
pub(crate) const PANEL_CORNER_RADIUS_POINTS: u8 = 6;

/// The width of a control's outline, in points.
pub(crate) const OUTLINE_POINTS: f32 = 1.0;

/// A colour of the theme as the interface library takes it.
pub(crate) const fn colour(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

/// A control's outline in `rgb`: a line [`OUTLINE_POINTS`] wide. The theme
/// sets it on the library's controls, and every screen that paints a
/// control's or a swatch's outline by hand takes it from here.
pub(crate) fn outline_stroke(rgb: Rgb) -> Stroke {
    Stroke::new(OUTLINE_POINTS, colour(rgb))
}

/// The outline of one of a set of controls painted by hand, where one of
/// the set is the chosen one: twice as heavy and in the text colour when
/// `chosen` (R11.4: not by colour alone), in the text colour under the
/// pointer, and otherwise the controls' own. The battle's speed buttons, a
/// round robin's board tabs and the block of the player's own board, and
/// the Game over screen's player chooser take it.
pub(crate) fn choice_outline(chosen: bool, hovered: bool) -> Stroke {
    if chosen {
        Stroke::new(2.0 * OUTLINE_POINTS, colour(COLOURS.text))
    } else if hovered {
        outline_stroke(COLOURS.text)
    } else {
        outline_stroke(CONTROL_OUTLINE)
    }
}

/// Paints the box of a control painted by hand: `fill` under `outline`,
/// which is drawn inside `rect`, at the controls' corner radius. The
/// stepper, the icon buttons, the Settings screen's page list and key box,
/// the Replays screen's chosen row, and the cards, tabs and buttons that
/// the match screens paint call it.
pub(crate) fn paint_control_box(
    painter: &egui::Painter,
    rect: egui::Rect,
    fill: Color32,
    outline: Stroke,
) {
    painter.rect_filled(rect, CORNER_RADIUS_POINTS, fill);
    painter.rect_stroke(
        rect,
        CORNER_RADIUS_POINTS,
        outline,
        egui::StrokeKind::Inside,
    );
}

/// The font of a text style of section 10.13: one of the interface
/// library's built-in fonts at the size of that style.
pub(crate) fn font(style: &TextStyle) -> FontId {
    match style {
        TextStyle::Small => FontId::new(SMALL_POINTS, FontFamily::Proportional),
        TextStyle::Heading => FontId::new(HEADING_POINTS, FontFamily::Proportional),
        TextStyle::Monospace => FontId::new(BODY_POINTS, FontFamily::Monospace),
        TextStyle::Body | TextStyle::Button | TextStyle::Name(_) => {
            FontId::new(BODY_POINTS, FontFamily::Proportional)
        }
    }
}

/// The whole style of the interface: the colours of [`COLOURS`] on the
/// library's widgets, the type sizes of section 10.13 and the spacing
/// above. Built from the library's dark style, so whatever is not set here
/// keeps the library's dark value.
pub(crate) fn style() -> egui::Style {
    let mut style = egui::Style {
        visuals: egui::Visuals::dark(),
        ..egui::Style::default()
    };
    style.text_styles = [
        TextStyle::Small,
        TextStyle::Body,
        TextStyle::Monospace,
        TextStyle::Button,
        TextStyle::Heading,
    ]
    .into_iter()
    .map(|text_style| {
        let font = font(&text_style);
        (text_style, font)
    })
    .collect();
    set_spacing(&mut style.spacing);
    set_visuals(&mut style.visuals);
    // Section 11: a label is text, not a control. It takes no click, so it
    // is never mistaken for a stop or a target.
    style.interaction.selectable_labels = false;
    style
}

/// Puts the theme on the interface library's context, for both of its
/// light and dark styles, and chooses the dark one, so the system's theme
/// changes nothing. [`Ui::prepare`](super::router::Ui::prepare) calls it
/// before a pass begins, and the router when the context still does not
/// hold the theme ([`is_applied`]).
pub(crate) fn apply(ctx: &egui::Context) {
    let style = std::sync::Arc::new(style());
    ctx.set_style_of(egui::Theme::Dark, std::sync::Arc::clone(&style));
    ctx.set_style_of(egui::Theme::Light, style);
    ctx.set_theme(egui::ThemePreference::Dark);
}

/// Section 10.1, "Focus" (A155): while the keyboard is not in use, a focused
/// control is drawn with the plain outline, not the brighter one it shares
/// with a hovered or pressed control, so only a control the pointer is on
/// lights up. The router sets it each frame; it changes the style only when
/// the outline differs.
pub(crate) fn quiet_focus(ctx: &egui::Context, quiet: bool) {
    let wanted = if quiet {
        outline_stroke(CONTROL_OUTLINE)
    } else {
        outline_stroke(COLOURS.text)
    };
    if ctx.global_style().visuals.widgets.active.bg_stroke != wanted {
        ctx.all_styles_mut(|style| style.visuals.widgets.active.bg_stroke = wanted);
    }
}

/// Whether the context already holds the theme of [`apply`].
pub(crate) fn is_applied(ctx: &egui::Context) -> bool {
    let style = ctx.global_style();
    style.visuals.panel_fill == colour(COLOURS.panel)
        && style.text_styles.get(&TextStyle::Body) == Some(&font(&TextStyle::Body))
}

fn set_spacing(spacing: &mut egui::style::Spacing) {
    let [padding_x, padding_y] = BUTTON_PADDING_POINTS;
    spacing.item_spacing = egui::vec2(ITEM_SPACING_POINTS, ITEM_SPACING_POINTS);
    spacing.button_padding = egui::vec2(padding_x, padding_y);
    spacing.interact_size.y = CONTROL_HEIGHT_POINTS;
    spacing.window_margin = margin(PANEL_MARGIN_POINTS);
    spacing.menu_margin = margin(ITEM_SPACING_POINTS);
}

/// A margin of whole points on every side.
fn margin(points: f32) -> Margin {
    // The margins of this file are small whole numbers, well inside an `i8`.
    Margin::same(points as i8)
}

fn set_visuals(visuals: &mut egui::Visuals) {
    visuals.disabled_alpha = DISABLED_OPACITY;
    let text = colour(COLOURS.text);
    let outline = outline_stroke(CONTROL_OUTLINE);
    let raised = colour(COLOURS.raised);
    let control_corners = CornerRadius::same(CORNER_RADIUS_POINTS);

    visuals.dark_mode = true;
    visuals.override_text_color = None;
    visuals.weak_text_color = Some(colour(COLOURS.muted_text));
    visuals.hyperlink_color = colour(COLOURS.accent);
    visuals.warn_fg_color = colour(COLOURS.warning);
    visuals.error_fg_color = colour(COLOURS.warning);
    visuals.panel_fill = colour(COLOURS.panel);
    visuals.window_fill = colour(COLOURS.panel);
    visuals.window_stroke = outline;
    visuals.window_corner_radius = CornerRadius::same(PANEL_CORNER_RADIUS_POINTS);
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.menu_corner_radius = control_corners;
    visuals.faint_bg_color = colour(COLOURS.panel);
    // A text field is sunk into the surface: the background colour.
    visuals.extreme_bg_color = colour(COLOURS.background);
    visuals.text_edit_bg_color = Some(colour(COLOURS.background));
    visuals.selection.bg_fill = colour(COLOURS.accent);
    visuals.selection.stroke = outline_stroke(COLOURS.text_on_accent);
    visuals.text_cursor.stroke = Stroke::new(2.0, text);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = colour(COLOURS.panel);
    widgets.noninteractive.weak_bg_fill = colour(COLOURS.panel);
    widgets.noninteractive.bg_stroke = outline_stroke(DIVIDER);
    widgets.noninteractive.fg_stroke = outline_stroke(COLOURS.text);
    widgets.noninteractive.corner_radius = control_corners;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.bg_fill = raised;
        state.weak_bg_fill = raised;
        state.bg_stroke = outline;
        state.fg_stroke = outline_stroke(COLOURS.text);
        state.corner_radius = control_corners;
        state.expansion = 0.0;
    }
    // Hovered and pressed are told by a brighter outline; focus has its own
    // ring (section 11, R11.2), drawn by `focus`.
    widgets.hovered.bg_stroke = outline_stroke(COLOURS.text);
    widgets.active.bg_stroke = outline_stroke(COLOURS.text);
}

#[cfg(test)]
mod tests;
