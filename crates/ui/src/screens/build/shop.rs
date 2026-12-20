//! The shop, docked at the left (SPECS.md section 10.5, "Contents",
//! "Buying" and "Cannot buy"): the packs that are not banned, grouped by
//! tier, as one stop of the Tab order whose items the arrow keys move
//! between. A click or Enter on an item buys its pack at once; one that
//! cannot be bought is faded, and says why only when the player tries
//! (Q129, Q147).

use egui::{
    Align2, Color32, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind,
    TextStyle, Ui, WidgetInfo,
};
use sim::UnitKind;
use sim::data::pack;
use sim::rules::is_banned;

use super::{Build, State, texts, unit_count};
use crate::base::context::text;
use crate::base::focus::GroupAxis;
use crate::base::pieces::{
    Looks, NUMBER, faded_painter, fill, pack_name, paint_kind_icon, team_colour, thousands,
};
use crate::base::scale::TIER_STRIPE_WIDTH_POINTS;
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS,
    PANEL_MARGIN_POINTS, colour, font,
};

/// The packs in the order of the table of section 12.2: by tier, and in
/// each tier as the table lists them.
pub(super) const SHOP_ORDER: [UnitKind; UnitKind::COUNT] = [
    UnitKind::Chaff,
    UnitKind::Skirmisher,
    UnitKind::Scout,
    UnitKind::Sniper,
    UnitKind::Striker,
    UnitKind::Bruiser,
    UnitKind::Sentinel,
    UnitKind::Ranger,
    UnitKind::Dragoon,
    UnitKind::Berserker,
    UnitKind::Interceptor,
    UnitKind::Echo,
    UnitKind::Artillery,
    UnitKind::Shield,
];

/// The height of a shop item, in points: two lines of text.
const ITEM_POINTS: f32 = 48.0;

/// The packs the shop offers, in its order: every kind not banned in this
/// match.
pub(super) fn offered(build: &Build<'_>) -> Vec<UnitKind> {
    SHOP_ORDER
        .into_iter()
        .filter(|&kind| !is_banned(build.state(), kind))
        .collect()
}

/// Shows the shop in `ui`, its region, and returns the kind clicked (or
/// chosen with Enter) this frame, if one was, whether it can be bought or
/// not: the screen buys it or says why. Locked in, no item can be chosen.
pub(super) fn show(
    ui: &mut Ui,
    state: &mut State,
    build: &Build<'_>,
    looks: &Looks,
) -> Option<UnitKind> {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0, colour(COLOURS.panel));
    let inner = rect.shrink2(egui::vec2(
        PANEL_MARGIN_POINTS / 2.0,
        PANEL_MARGIN_POINTS / 2.0,
    ));
    let mut inner_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    inner_ui.set_clip_rect(inner.intersect(ui.clip_rect()));
    inner_ui.label(RichText::new(text(&texts::SHOP)).text_style(TextStyle::Heading));
    inner_ui.add_space(ITEM_SPACING_POINTS / 2.0);

    let kinds = offered(build);
    let fill_colour = team_colour(looks, build.view, build.slot());
    let mut chosen = None;
    let mut hovered = None;
    let mut focused = None;
    ScrollArea::vertical()
        .id_salt("build_shop_items")
        .auto_shrink([false, false])
        .show(&mut inner_ui, |ui| {
            let mut tier_shown = 0;
            for (index, &kind) in kinds.iter().enumerate() {
                let row = pack(kind);
                if row.tier != tier_shown {
                    tier_shown = row.tier;
                    tier_heading(ui, row.tier);
                }
                if !build.planning() {
                    // Locked in: the items are disabled as every control
                    // that changes the plan is, and egui's disabled state
                    // fades them (section 10.5, "Locked in").
                    ui.add_enabled_ui(false, |ui| {
                        item(ui, Sense::hover(), kind, false, fill_colour, looks)
                    });
                    continue;
                }
                let buyable = build.can_buy(kind).is_ok();
                let response =
                    state
                        .shop
                        .item(ui, index, kinds.len(), GroupAxis::Vertical, |ui, sense| {
                            item(ui, sense, kind, buyable, fill_colour, looks)
                        });
                // Focus stays on the item, which the group gives a clicked
                // one (section 10.5, "Buying").
                if response.clicked() {
                    chosen = Some(kind);
                }
                if let Some(pointer) = response.hover_pos() {
                    hovered = Some((kind, pointer));
                } else if response.has_focus() {
                    focused = Some((kind, response.rect));
                }
            }
        });
    // Section 10.5, "The shop's stat block" (Q232): beside the pointer on
    // an item, or else beside the focused item; never while locked in.
    if build.planning() {
        let place = match (hovered, focused) {
            (Some((kind, pointer)), _) => Some((kind, pointer + egui::vec2(16.0, 16.0))),
            (None, Some((kind, item))) => Some((
                kind,
                egui::pos2(item.right() + ITEM_SPACING_POINTS, item.top()),
            )),
            (None, None) => None,
        };
        if let Some((kind, at)) = place {
            stat_block(ui.ctx(), build, looks, fill_colour, kind, at);
        }
    }
    chosen
}

/// The stat block's stats stand in the info box's grid of three columns.
const STAT_COLUMNS: usize = 3;

/// The width of the shop's stat block, in points.
const STAT_BLOCK_POINTS: f32 = 340.0;

/// The shop's stat block (section 10.5; Q232): the kind's shape, the
/// pack's name, unit count and cost, the kind's one-line summary, and the
/// pack's effective stats with the info box's icons, in its grid, counting
/// the local player's techs. It holds no control and takes no click, and it
/// is painted rather than built of labels: it repeats the item it stands
/// beside, which already names itself (R11.7). It is moved inside the
/// window where it would not fit.
fn stat_block(
    ctx: &egui::Context,
    build: &Build<'_>,
    looks: &Looks,
    icon_fill: Color32,
    kind: UnitKind,
    at: egui::Pos2,
) {
    let row = pack(kind);
    let techs = super::info_box::player_techs(build, build.slot(), kind);
    let lines = super::info_box::box_stats(kind, &techs, 1);
    let stat_rows = lines.len().div_ceil(STAT_COLUMNS);
    let window = ctx.content_rect();
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    let body = font(&TextStyle::Body);
    let small = font(&TextStyle::Small);
    let margin = PANEL_MARGIN_POINTS / 2.0;
    let line = BODY_POINTS + 4.0;
    egui::Area::new(egui::Id::unique("build_shop_stat_block"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(at)
        .constrain_to(window)
        .show(ctx, |ui| {
            let painter = ui.painter().clone();
            let width = STAT_BLOCK_POINTS.min(window.width());
            let inner = width - 2.0 * margin;
            let summary = painter.layout(
                crate::screens::units::summary(kind).to_string(),
                small.clone(),
                text_colour,
                inner,
            );
            let height = 2.0 * margin
                + line
                + summary.size().y
                + ITEM_SPACING_POINTS
                + line * stat_rows as f32;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
            painter.rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.panel));
            painter.rect_stroke(
                rect,
                CORNER_RADIUS_POINTS,
                Stroke::new(1.0, colour(CONTROL_OUTLINE)),
                StrokeKind::Inside,
            );
            let left = rect.left() + margin;
            let mut y = rect.top() + margin;
            let icon =
                Rect::from_min_size(egui::pos2(left, y + 2.0), egui::Vec2::splat(BODY_POINTS));
            paint_kind_icon(&painter, icon, &(looks.kind)(kind), icon_fill);
            painter.text(
                egui::pos2(left + BODY_POINTS + ITEM_SPACING_POINTS, y),
                Align2::LEFT_TOP,
                pack_name(kind),
                body.clone(),
                text_colour,
            );
            let cost = fill(&texts::COST, &[(NUMBER, &thousands(row.cost.into()))]);
            painter.text(
                egui::pos2(rect.right() - margin, y + 2.0),
                Align2::RIGHT_TOP,
                format!("{} · {cost}", unit_count(kind)),
                small.clone(),
                muted,
            );
            y += line;
            let summary_height = summary.size().y;
            painter.galley(egui::pos2(left, y), summary, text_colour);
            y += summary_height + ITEM_SPACING_POINTS;
            // The stats with the info box's icons, in its grid of three
            // columns (section 10.5; UI16).
            let column = inner / STAT_COLUMNS as f32;
            for (index, stat) in lines.into_iter().enumerate() {
                let cell_left = left + column * (index % STAT_COLUMNS) as f32;
                let cell_top = y + line * (index / STAT_COLUMNS) as f32;
                let icon = Rect::from_min_size(
                    egui::pos2(
                        cell_left,
                        cell_top + (line - super::icons::ICON_POINTS) / 2.0,
                    ),
                    egui::Vec2::splat(super::icons::ICON_POINTS),
                );
                // DPS carries its letters where an icon would stand
                // (A171).
                let label = if stat.stat == super::icons::Stat::Dps {
                    painter.text(
                        egui::pos2(cell_left, cell_top + 2.0),
                        Align2::LEFT_TOP,
                        stat.name,
                        small.clone(),
                        muted,
                    )
                } else {
                    super::icons::paint(&painter, icon, stat.stat, text_colour);
                    icon
                };
                let shown = painter.text(
                    egui::pos2(label.right() + ITEM_SPACING_POINTS / 2.0, cell_top),
                    Align2::LEFT_TOP,
                    stat.value,
                    body.clone(),
                    text_colour,
                );
                if let Some(base) = stat.base {
                    painter.text(
                        egui::pos2(shown.right() + ITEM_SPACING_POINTS / 2.0, cell_top + 2.0),
                        Align2::LEFT_TOP,
                        base,
                        small.clone(),
                        muted,
                    );
                }
            }
        });
}

/// A tier's heading, which names the tier. Each item shows its own price,
/// so the heading carries none (section 10.5; Q152).
fn tier_heading(ui: &mut Ui, tier: u32) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    ui.label(
        RichText::new(fill(&texts::TIER, &[(NUMBER, &tier.to_string())]))
            .text_style(TextStyle::Small)
            .color(colour(COLOURS.muted_text)),
    );
}

/// One shop item: the tier's stripe down its left edge, the kind's shape,
/// the pack's name, its unit count and its cost. One that cannot be bought
/// is drawn whole at 50% opacity, as a disabled control is (section 10.1),
/// with no reason on it; it still takes a click, to say why (Q129).
fn item(
    ui: &mut Ui,
    sense: Sense,
    kind: UnitKind,
    buyable: bool,
    icon_fill: Color32,
    looks: &Looks,
) -> Response {
    let row = pack(kind);
    let width = ui.available_width().max(0.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, ITEM_POINTS), sense);
    let name = pack_name(kind);
    let enabled = buyable && ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = faded_painter(ui, rect.expand(1.0), !buyable);
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    painter.rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.raised));
    painter.rect_stroke(
        rect,
        CORNER_RADIUS_POINTS,
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
        StrokeKind::Inside,
    );
    if let Some(stripe) = COLOURS.tier_stripe(row.tier) {
        let stripe_rect = Rect::from_min_size(
            rect.min,
            egui::vec2(TIER_STRIPE_WIDTH_POINTS, rect.height()),
        );
        painter.rect_filled(stripe_rect, 0, colour(stripe));
    }
    let icon = Rect::from_center_size(
        egui::pos2(rect.left() + 28.0, rect.center().y),
        egui::Vec2::splat(BODY_POINTS + 4.0),
    );
    paint_kind_icon(&painter, icon, &(looks.kind)(kind), icon_fill);
    let text_left = rect.left() + 52.0;
    let cost = thousands(row.cost.into());
    let cost_galley = painter.layout_no_wrap(cost, font(&TextStyle::Body), text_colour);
    let cost_left = rect.right() - 10.0 - cost_galley.size().x;
    painter.galley(
        egui::pos2(cost_left, rect.top() + 6.0),
        cost_galley,
        text_colour,
    );
    let words = painter.with_clip_rect(
        Rect::from_min_max(
            egui::pos2(text_left, rect.top()),
            egui::pos2((cost_left - 4.0).max(text_left), rect.bottom()),
        )
        .intersect(painter.clip_rect()),
    );
    words.text(
        egui::pos2(text_left, rect.top() + 6.0),
        Align2::LEFT_TOP,
        name,
        font(&TextStyle::Body),
        text_colour,
    );
    let second = unit_count(kind);
    let full_rect = Rect::from_min_max(
        egui::pos2(text_left, rect.top()),
        egui::pos2(rect.right() - 6.0, rect.bottom()),
    );
    painter
        .with_clip_rect(full_rect.intersect(painter.clip_rect()))
        .text(
            egui::pos2(text_left, rect.bottom() - 6.0),
            Align2::LEFT_BOTTOM,
            second,
            font(&TextStyle::Small),
            muted,
        );
    response
}
