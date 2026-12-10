//! The shop, docked at the left (SPECS.md section 10.5, "Contents" and
//! "Cannot buy"): the packs that are not banned, grouped by tier, as one
//! stop of the Tab order whose items the arrow keys move between.

use egui::{
    Align2, Color32, Rect, Response, RichText, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind,
    TextStyle, Ui, WidgetInfo,
};
use sim::UnitKind;
use sim::data::pack;
use sim::rules::is_banned;

use super::{Build, State, refusal_words, texts, unit_count};
use crate::base::context::text;
use crate::base::focus::{self, GroupAxis};
use crate::base::pieces::{Looks, NUMBER, fill, paint_kind_icon, thousands};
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

/// Shows the shop in `ui`, its region, and returns the kind chosen this
/// frame, if one was.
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
    let fill_colour = team_fill(build, looks);
    let mut chosen = None;
    ScrollArea::vertical()
        .id_salt("build_shop_items")
        .auto_shrink([false, false])
        .show(&mut inner_ui, |ui| {
            let mut tier_shown = 0;
            for (index, &kind) in kinds.iter().enumerate() {
                let row = pack(kind);
                if row.tier != tier_shown {
                    tier_shown = row.tier;
                    tier_heading(ui, row.tier, row.cost);
                }
                let buyable = build.can_buy(kind);
                let enabled = build.planning() && buyable.is_ok();
                let reason = buyable.err().and_then(refusal_words);
                let response = if build.planning() {
                    state
                        .shop
                        .item(ui, index, kinds.len(), GroupAxis::Vertical, |ui, sense| {
                            item(
                                ui,
                                sense,
                                kind,
                                enabled,
                                reason.as_deref(),
                                fill_colour,
                                looks,
                            )
                        })
                } else {
                    item(ui, Sense::hover(), kind, false, None, fill_colour, looks)
                };
                if response.clicked() && enabled {
                    chosen = Some(kind);
                    // The field takes focus, not the item (section 10.5).
                    state.shop = focus::Group::starting_at(index);
                }
            }
        });
    chosen
}

/// The local player's team colour, which the shop's icons are filled with.
fn team_fill(build: &Build<'_>, looks: &Looks) -> Color32 {
    build
        .view
        .players
        .iter()
        .find(|player| player.slot == build.slot())
        .and_then(|player| (looks.team)(player.colour))
        .map_or(colour(COLOURS.text), |row| colour(row.colour))
}

/// A tier's heading, which names the tier, with what its packs cost.
fn tier_heading(ui: &mut Ui, tier: u32, cost: u32) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    ui.horizontal(|ui| {
        let muted = colour(COLOURS.muted_text);
        ui.label(
            RichText::new(fill(&texts::TIER, &[(NUMBER, &tier.to_string())]))
                .text_style(TextStyle::Small)
                .color(muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(fill(
                    &texts::TIER_COST,
                    &[(NUMBER, &thousands(cost.into()))],
                ))
                .text_style(TextStyle::Small)
                .color(muted),
            );
        });
    });
}

/// One shop item: the tier's stripe down its left edge, the kind's shape,
/// the pack's name, its unit count and its cost. One that cannot be bought
/// has a dashed frame and says why in place of the unit count.
fn item(
    ui: &mut Ui,
    sense: Sense,
    kind: UnitKind,
    enabled: bool,
    reason: Option<&str>,
    icon_fill: Color32,
    looks: &Looks,
) -> Response {
    let row = pack(kind);
    let width = ui.available_width().max(0.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, ITEM_POINTS), sense);
    let name = texts::pack_name(kind);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter_at(rect.expand(1.0));
    let faded = |colour: Color32| {
        if enabled {
            colour
        } else {
            colour.gamma_multiply(0.5)
        }
    };
    let text_colour = faded(colour(COLOURS.text));
    let muted = colour(COLOURS.muted_text);
    painter.rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.raised));
    if enabled {
        painter.rect_stroke(
            rect,
            CORNER_RADIUS_POINTS,
            Stroke::new(1.0, colour(CONTROL_OUTLINE)),
            StrokeKind::Inside,
        );
    } else {
        dashed_frame(&painter, rect.shrink(0.5), colour(CONTROL_OUTLINE));
    }
    if let Some(stripe) = COLOURS.tier_stripe(row.tier) {
        let stripe_rect = Rect::from_min_size(
            rect.min,
            egui::vec2(TIER_STRIPE_WIDTH_POINTS, rect.height()),
        );
        painter.rect_filled(stripe_rect, 0, faded(colour(stripe)));
    }
    let icon = Rect::from_center_size(
        egui::pos2(rect.left() + 28.0, rect.center().y),
        egui::Vec2::splat(BODY_POINTS + 4.0),
    );
    paint_kind_icon(&painter, icon, &(looks.kind)(kind), faded(icon_fill));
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
    let second = reason.map_or_else(|| unit_count(kind), str::to_string);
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

/// A frame of dashes: the mark of a shop item that cannot be bought, so the
/// state is not told by colour alone.
fn dashed_frame(painter: &egui::Painter, rect: Rect, colour: Color32) {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    painter.extend(Shape::dashed_line(
        &corners,
        Stroke::new(1.0, colour),
        4.0,
        3.0,
    ));
}
