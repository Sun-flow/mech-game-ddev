//! Scale and layout (SPECS.md section 10.13, W10): points, the interface
//! scale setting, and the helpers by which a screen keeps every control
//! visible from 75% to 200%.
//!
//! Owned by package 12, which writes the rest of this file. The measures
//! below belong to the interface: they are numbers section 10 gives for the
//! match screens, kept once so that the screens which share them agree.

/// Section 10.1, "Bars": the height of the top bar of a match screen and of
/// its bottom row (the Build toolbar, the Battle status row), in points.
/// Each is one line high; the arena view takes everything between them that
/// a docked panel does not.
pub const MATCH_BAR_HEIGHT_POINTS: f32 = 40.0;

/// Section 10.5: the width of the stripe down the left edge of a shop item,
/// in its tier's colour, in points.
pub const TIER_STRIPE_WIDTH_POINTS: f32 = 4.0;

/// Section 10.7, "Damage this round": the gap between two segments of a
/// bar, in points.
pub const CHART_SEGMENT_GAP_POINTS: f32 = 2.0;

/// Section 10.7, "Damage this round": how many rows show before the list
/// scrolls.
pub const DAMAGE_CHART_ROWS_SHOWN: usize = 8;

/// Section 10.13: the lowest interface scale, in per cent.
pub const SCALE_MIN_PERCENT: u32 = 75;

/// Section 10.13: the highest interface scale, in per cent.
pub const SCALE_MAX_PERCENT: u32 = 200;

/// Section 12.11: the interface scale moves in steps of 1% (Q118).
pub const SCALE_STEP_PERCENT: u32 = 1;

/// Section 10.13: the smallest window every screen must fit at every scale,
/// in logical pixels: 1,280 x 720.
pub const SMALLEST_WINDOW: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// Every interface scale the settings offer, every whole per cent from 75%
/// to 200%:
/// the scales a layout is checked at (section 10.13, W10).
pub fn every_scale() -> impl Iterator<Item = u32> {
    (SCALE_MIN_PERCENT..=SCALE_MAX_PERCENT).step_by(SCALE_STEP_PERCENT as usize)
}

/// The interface library's zoom factor for an interface scale in per cent:
/// one point is one logical pixel times this (section 10.13). A value
/// outside 75 to 200 is taken as the nearest end, as the settings file's
/// loader would clamp it (section 12.11).
pub fn zoom(scale_percent: u32) -> f32 {
    let clamped = scale_percent.clamp(SCALE_MIN_PERCENT, SCALE_MAX_PERCENT);
    // 75 to 200 are exact in an f32.
    clamped as f32 / 100.0
}

/// Sets the interface scale on the context: its zoom factor, which the
/// library applies from the next frame. Nothing changes when it already
/// holds this scale. The router calls it each frame with the setting in
/// effect, so a changed scale takes effect at once after Apply (section
/// 10.9).
pub fn apply(ctx: &egui::Context, scale_percent: u32) {
    let zoom = zoom(scale_percent);
    if ctx.zoom_factor() != zoom {
        ctx.set_zoom_factor(zoom);
    }
}

/// The size in points of a window of `window` logical pixels at an
/// interface scale: 1,280 x 720 at 200% is 640 x 360 points. This is the
/// room a screen has to lay out every control in.
pub fn window_in_points(window: egui::Vec2, scale_percent: u32) -> egui::Vec2 {
    window / zoom(scale_percent)
}

/// A rectangle laid out in points, as the camera and `render` take it: in
/// logical pixels (section 10.12, "The view"). `zoom` is the context's zoom
/// factor ([`zoom`] of the setting).
pub fn view_rect(rect: egui::Rect, zoom: f32) -> camera::ViewRect {
    camera::ViewRect {
        x: rect.min.x * zoom,
        y: rect.min.y * zoom,
        width: rect.width().max(0.0) * zoom,
        height: rect.height().max(0.0) * zoom,
    }
}

/// The other way: a rectangle in logical pixels, such as the arena view a
/// screen reported, in the points the interface lays out in.
pub fn rect_in_points(view: camera::ViewRect, zoom: f32) -> egui::Rect {
    let zoom = if zoom > 0.0 { zoom } else { 1.0 };
    egui::Rect::from_min_size(
        egui::pos2(view.x / zoom, view.y / zoom),
        egui::vec2(view.width / zoom, view.height / zoom),
    )
}

/// Section 10.13: "panels may become narrower but never overlap". The
/// widths of panels docked side by side in a row `available` points wide,
/// each as wide as it would like (`preferred`) while they fit and all
/// narrowed by the same factor when they do not, so that `keep_free` points
/// stay between them for what is not docked (on a match screen, the arena
/// view). Never negative.
pub fn docked_widths<const N: usize>(
    available: f32,
    preferred: [f32; N],
    keep_free: f32,
) -> [f32; N] {
    let room = (available - keep_free).max(0.0);
    let wanted: f32 = preferred.iter().map(|width| width.max(0.0)).sum();
    let factor = if wanted > room && wanted > 0.0 {
        room / wanted
    } else {
        1.0
    };
    preferred.map(|width| width.max(0.0) * factor)
}

#[cfg(test)]
mod tests;
