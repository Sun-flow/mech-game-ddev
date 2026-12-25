//! The shop, docked at the left (SPECS.md section 10.5, "Contents",
//! "Buying" and "Cannot buy"): the packs that are not banned, grouped by
//! tier, as one stop of the Tab order whose items the arrow keys move
//! between. A click or Enter on an item buys its pack at once; one that
//! cannot be bought is faded, and says why only when the player tries
//! (Q129, Q147). After Lock in every item is faded and a try says "Locked
//! in"; the items keep their stop and the stat block (A192).

use egui::{
    Align2, Color32, Rect, Response, RichText, Role, ScrollArea, Sense, TextStyle, Ui, WidgetInfo,
};
use sim::UnitKind;
use sim::data::pack;
use sim::rules::bought_level;
use sim::rules::is_banned;

use super::info_box::StatLine;
use super::{Build, State, texts, unit_count};
use crate::base::context::text;
use crate::base::focus::GroupAxis;
use crate::base::pieces::{
    Looks, NUMBER, faded_painter, fill, pack_name, paint_kind_icon, small_muted, team_colour,
    thousands,
};
use crate::base::scale::TIER_STRIPE_WIDTH_POINTS;
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_OUTLINE, DIVIDER, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS,
    colour, font, outline_stroke, paint_control_box,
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
    UnitKind::Seeder,
    UnitKind::Artillery,
    UnitKind::Shield,
    UnitKind::Summoner,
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
/// not: the screen buys it or says why, "Locked in" once the plan is locked
/// in.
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
    let mut list = ScrollArea::vertical()
        .id_salt("build_shop_items")
        .auto_shrink([false, false]);
    if std::mem::take(&mut state.shop_to_top) {
        // A new match: the list starts at its top, wherever the last
        // match left it (section 10.5, "The shop").
        list = list.vertical_scroll_offset(0.0);
    }
    list.show(&mut inner_ui, |ui| {
        let mut tier_shown = 0;
        for (index, &kind) in kinds.iter().enumerate() {
            let row = pack(kind);
            if row.tier != tier_shown {
                tier_shown = row.tier;
                tier_heading(ui, row.tier);
            }
            // Locked in, every item is faded as one that cannot be
            // bought is, and keeps its place, its stop and its click,
            // which says "Locked in" (section 10.5, "Locked in"; A192).
            let buyable = build.planning() && build.can_buy(kind).is_ok();
            let response =
                state
                    .shop
                    .item(ui, index, kinds.len(), GroupAxis::Vertical, |ui, sense| {
                        item(
                            ui,
                            sense,
                            (kind, build.pack_price(kind)),
                            buyable,
                            fill_colour,
                            looks,
                        )
                    });
            // Focus stays on the item, which the group gives a clicked
            // one (section 10.5, "Buying").
            if response.clicked() {
                chosen = Some(kind);
            }
            if kind == UnitKind::Chaff {
                // Section 10.17: the tutorial's third step points here.
                crate::base::pieces::coach::mark(
                    ui,
                    crate::base::pieces::coach::Target::Chaff,
                    response.rect,
                );
            }
            if let Some(pointer) = response.hover_pos() {
                hovered = Some((kind, pointer));
            } else if response.has_focus() {
                focused = Some((kind, response.rect));
            }
        }
    });
    // Section 10.5, "The shop's stat block" (Q232): beside the pointer on
    // an item, or else beside the focused item, while planning and after
    // Lock in alike (A192).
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
    let price = build.pack_price(kind);
    let lines = build
        .player(build.slot())
        .map(|player| super::info_box::player_box_stats(player, kind, bought_level(player, kind)))
        .unwrap_or_default();
    let thrall = build.player(build.slot()).and_then(|player| {
        super::info_box::thrall_box_stats(player, kind, bought_level(player, kind))
    });
    let mut stat_rows = lines.len().div_ceil(STAT_COLUMNS);
    if let Some(thrall) = &thrall {
        // Its heading, and its own grid.
        stat_rows += 1 + thrall.len().div_ceil(STAT_COLUMNS);
    }
    let window = ctx.content_rect();
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    let body = font(&TextStyle::Body);
    let small = font(&TextStyle::Small);
    let margin = PANEL_MARGIN_POINTS / 2.0;
    let line = LINE_POINTS;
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
                + line * stat_rows as f32
                + if thrall.is_some() {
                    ITEM_SPACING_POINTS
                } else {
                    0.0
                };
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
            paint_control_box(
                &painter,
                rect,
                colour(COLOURS.panel),
                outline_stroke(CONTROL_OUTLINE),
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
            let cost = fill(&texts::COST, &[(NUMBER, &thousands(price.into()))]);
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
            let own_rows = lines.len().div_ceil(STAT_COLUMNS) as f32;
            paint_stats(&painter, egui::pos2(left, y), inner, &lines);
            y += line * own_rows;
            // Under the Summoner's stats, after a thin line, those of the
            // Thralls it summons (section 10.5; R21.13).
            if let Some(thrall) = &thrall {
                let middle = y + ITEM_SPACING_POINTS / 2.0;
                painter.hline(
                    left..=left + inner,
                    middle,
                    egui::Stroke::new(1.0, colour(DIVIDER)),
                );
                y += ITEM_SPACING_POINTS;
                let icon =
                    Rect::from_min_size(egui::pos2(left, y + 2.0), egui::Vec2::splat(BODY_POINTS));
                paint_kind_icon(&painter, icon, &(looks.kind)(UnitKind::Thrall), icon_fill);
                painter.text(
                    egui::pos2(left + BODY_POINTS + ITEM_SPACING_POINTS, y + 2.0),
                    Align2::LEFT_TOP,
                    text(&texts::EACH_THRALL),
                    small.clone(),
                    text_colour,
                );
                y += line;
                paint_stats(&painter, egui::pos2(left, y), inner, thrall);
            }
        });
}

/// The height of a line of the stat block, in points.
const LINE_POINTS: f32 = BODY_POINTS + 4.0;

/// Paints `lines` with the info box's icons, in its grid of three columns
/// (section 10.5; UI16), from `at` on and `width` wide.
fn paint_stats(painter: &egui::Painter, at: egui::Pos2, width: f32, lines: &[StatLine]) {
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    let body = font(&TextStyle::Body);
    let small = font(&TextStyle::Small);
    let column = width / STAT_COLUMNS as f32;
    for (index, stat) in lines.iter().enumerate() {
        let cell_left = at.x + column * (index % STAT_COLUMNS) as f32;
        let cell_top = at.y + LINE_POINTS * (index / STAT_COLUMNS) as f32;
        let icon = Rect::from_min_size(
            egui::pos2(
                cell_left,
                cell_top + (LINE_POINTS - super::icons::ICON_POINTS) / 2.0,
            ),
            egui::Vec2::splat(super::icons::ICON_POINTS),
        );
        // DPS carries its letters where an icon would stand (A171).
        let label = if stat.stat == super::icons::Stat::Dps {
            painter.text(
                egui::pos2(cell_left, cell_top + 2.0),
                Align2::LEFT_TOP,
                stat.name,
                small.clone(),
                muted,
            )
        } else {
            super::icons::paint(painter, icon, stat.stat, text_colour);
            icon
        };
        let shown = painter.text(
            egui::pos2(label.right() + ITEM_SPACING_POINTS / 2.0, cell_top),
            Align2::LEFT_TOP,
            &stat.value,
            body.clone(),
            text_colour,
        );
        if let Some(base) = &stat.base {
            painter.text(
                egui::pos2(shown.right() + ITEM_SPACING_POINTS / 2.0, cell_top + 2.0),
                Align2::LEFT_TOP,
                base,
                small.clone(),
                muted,
            );
        }
    }
}

/// A tier's heading, which names the tier. Each item shows its own price,
/// so the heading carries none (section 10.5; Q152).
fn tier_heading(ui: &mut Ui, tier: u32) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    ui.label(small_muted(fill(
        &texts::TIER,
        &[(NUMBER, &tier.to_string())],
    )));
}

/// One shop item: the tier's stripe down its left edge, the kind's shape,
/// the pack's name, its unit count and its `price`. One that cannot be bought
/// is drawn whole at 50% opacity, as a disabled control is (section 10.1),
/// with no reason on it; it still takes a click, to say why (Q129). After
/// Lock in none is `buyable`.
fn item(
    ui: &mut Ui,
    sense: Sense,
    (kind, price): (UnitKind, u32),
    buyable: bool,
    icon_fill: Color32,
    looks: &Looks,
) -> Response {
    let row = pack(kind);
    let width = ui.available_width().max(0.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, ITEM_POINTS), sense);
    let name = pack_name(kind);
    let enabled = buyable;
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = faded_painter(ui, rect.expand(1.0), !buyable);
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    paint_control_box(
        &painter,
        rect,
        colour(COLOURS.raised),
        outline_stroke(CONTROL_OUTLINE),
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
    let cost = thousands(price.into());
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
