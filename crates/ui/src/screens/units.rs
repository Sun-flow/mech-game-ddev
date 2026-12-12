//! The Units guide (SPECS.md section 10.15): every unit kind's stats, its
//! range against the other kinds and how it is played, behind one icon.
//!
//! Added for the first playtest (brief B0.6, finding F1). The guide is a
//! panel the router opens over the main menu, the escape menu or the Build
//! screen when their Units icon is pressed ([`icon_button`]); its own icon,
//! drawn pressed in at its top right, and Escape close it. What it shows
//! comes from the data tables of section 12 and from the texts below, never
//! from the match: the stats are each kind's before techs (Q234). The
//! one-line summary of each kind is also the shop's (section 10.5).

#[cfg(test)]
mod tests;

use egui::{
    Align, Align2, Area, Color32, EventFilter, Frame, Id, Key, Layout, Margin, Modifiers, Order,
    Rect, Response, RichText, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    UiBuilder, UiKind, Vec2, WidgetInfo,
};
use session::view::Place;
use sim::data::{pack, packs, techs_for, unit_stats};
use sim::{Fx, UnitKind};

use crate::base::context::{ScreenContext, text};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    ICON_BUTTON_POINTS, NAME, NUMBER, fill, kind_icon, kind_name, pack_name,
};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, DIVIDER, ITEM_SPACING_POINTS, OUTLINE_POINTS,
    PANEL_CORNER_RADIUS_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font,
};
use crate::screens::build::{number, stats, tech_effect, tech_name, unit_count};

/// What the guide keeps from one frame to the next, and from one opening to
/// the next until the game closes: the chosen kind, and how far its
/// details are scrolled.
#[derive(Debug, Default)]
pub struct State {
    /// The list of kinds; its current item is the chosen kind, Chaff at
    /// first (Q232).
    list: Group,
    /// The kind whose details were shown last, to scroll a newly chosen
    /// kind back to its top.
    shown: Option<UnitKind>,
    /// How far the details are scrolled, in points, as last drawn.
    offset: f32,
    /// The most they can be scrolled, as last drawn.
    max_offset: f32,
}

impl State {
    /// The chosen kind.
    pub(crate) fn chosen(&self) -> UnitKind {
        packs()[self.list.current().min(UnitKind::COUNT - 1)].kind
    }
}

/// The id of the guide's panel, and of its layer.
pub(crate) fn layer_id() -> Id {
    Id::unique("units_guide")
}

/// The widest the panel grows, in points.
const PANEL_MAX_POINTS: f32 = 1_000.0;

/// The panel's distance from the window's left and bottom edges at its
/// largest, in points; it is flush with the top and right edges, so its
/// pressed icon lies where the main menu and the Build top bar draw theirs.
const PANEL_GAP_POINTS: f32 = 16.0;

/// The width of the list of kinds, in points, at most.
const LIST_POINTS: f32 = 220.0;

/// The height of the header, in points: one bar, as the match top bar.
const HEADER_POINTS: f32 = 40.0;

/// The height of one row of the range chart, in points.
const CHART_ROW_POINTS: f32 = SMALL_POINTS + 4.0;

/// How far Up and Down scroll the details, in points.
const KEY_SCROLL_POINTS: f32 = 48.0;

// ---------------------------------------------------------------------------
// The icon.
// ---------------------------------------------------------------------------

/// Where the Units icon is drawn on the main menu and the Build top bar:
/// the window's top right corner, 16 points in from the right and centred
/// in a bar 40 points high, which is where the guide draws its own.
pub(crate) fn corner_rect(window: Rect) -> Rect {
    Rect::from_min_size(
        egui::pos2(
            window.right() - PANEL_MARGIN_POINTS - ICON_BUTTON_POINTS,
            window.top() + (HEADER_POINTS - ICON_BUTTON_POINTS) / 2.0,
        ),
        Vec2::splat(ICON_BUTTON_POINTS),
    )
}

/// The Units icon (section 10.15): an open book on a button one control
/// high and as wide, named "Units" by its tooltip, also on keyboard focus
/// (R11.7). `pressed` draws it pressed in, as the guide's own icon is while
/// the guide is open: the background colour with a full outline in the
/// text colour, so it does not rely on colour (W4).
pub(crate) fn icon_button(ui: &mut Ui, pressed: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(ICON_BUTTON_POINTS), Sense::click());
    let name = text(&ICON);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, pressed, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (fill_colour, outline) = if pressed {
            (colour(COLOURS.background), colour(COLOURS.text))
        } else {
            (colour(COLOURS.raised), colour(CONTROL_OUTLINE))
        };
        painter.rect_filled(rect, CORNER_RADIUS_POINTS, fill_colour);
        painter.rect_stroke(
            rect,
            CORNER_RADIUS_POINTS,
            Stroke::new(OUTLINE_POINTS, outline),
            StrokeKind::Inside,
        );
        paint_book(painter, rect, colour(COLOURS.text));
    }
    focus::tooltip(response, name)
}

/// An open book, two pages meeting at the spine, in `rect`.
fn paint_book(painter: &egui::Painter, rect: Rect, ink: Color32) {
    let s = rect.height() / 32.0;
    let c = rect.center();
    let p = |x: f32, y: f32| egui::pos2(c.x + x * s, c.y + y * s);
    let stroke = Stroke::new(1.5 * s.max(1.0), ink);
    for side in [-1.0, 1.0] {
        let page = vec![
            p(0.0, -6.0),
            p(10.0 * side, -9.0),
            p(10.0 * side, 7.0),
            p(0.0, 10.0),
        ];
        painter.add(Shape::closed_line(page, stroke));
    }
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// Shows the guide for one frame, over whatever opened it. The router
/// opens it, draws the screen under it without input, and closes it on a
/// press of Escape it did not take.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    context.out.menu_open = true;
    let ctx = context.egui.clone();
    let window = context.ui.max_rect();
    let width = PANEL_MAX_POINTS
        .min(window.width() - 2.0 * PANEL_GAP_POINTS)
        .max(0.0);
    let height = (window.height() - PANEL_GAP_POINTS).max(0.0);
    let opening = context.opened && focus::focused(&ctx).is_none();
    let fill_colour = icon_fill(context);
    let looks = context.looks;
    let frame = Frame::new()
        .fill(colour(COLOURS.panel))
        .stroke(Stroke::new(OUTLINE_POINTS, colour(DIVIDER)))
        .corner_radius(PANEL_CORNER_RADIUS_POINTS)
        .inner_margin(Margin {
            left: PANEL_MARGIN_POINTS as i8,
            right: PANEL_MARGIN_POINTS as i8,
            top: 0,
            bottom: PANEL_MARGIN_POINTS as i8,
        });
    let area = Area::new(layer_id())
        .kind(UiKind::Modal)
        .order(Order::Foreground)
        .interactable(true)
        .fixed_pos(egui::pos2(window.right() - width, window.top()));
    let mut close = false;
    egui::Modal::new(layer_id())
        .area(area)
        .frame(frame)
        .show(&ctx, |ui| {
            let inner = egui::vec2(
                (width - 2.0 * PANEL_MARGIN_POINTS).max(0.0),
                (height - PANEL_MARGIN_POINTS).max(0.0),
            );
            ui.set_min_size(inner);
            ui.set_max_size(inner);
            close = header(ui);
            let rest = ui.available_rect_before_wrap();
            let list_width = LIST_POINTS.min(rest.width() * 0.35);
            let list_rect = Rect::from_min_size(rest.min, egui::vec2(list_width, rest.height()));
            let detail_rect = Rect::from_min_max(
                egui::pos2(list_rect.right() + PANEL_MARGIN_POINTS, rest.top()),
                rest.max,
            );
            ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
                list(ui, state, &looks, fill_colour, opening);
            });
            ui.scope_builder(UiBuilder::new().max_rect(detail_rect), |ui| {
                details(ui, state, &looks, fill_colour);
            });
            ui.allocate_rect(rest, Sense::hover());
        });
    if close {
        context.close();
    }
}

/// The colour of the kinds' shapes: the local player's team colour in a
/// match, otherwise the first team entry's (section 10.15).
fn icon_fill(context: &ScreenContext<'_, '_>) -> Color32 {
    let entry = match &context.input.view.place {
        Place::Match(in_match) => in_match
            .players
            .iter()
            .find(|player| player.slot == in_match.local_slot)
            .map_or(1, |player| player.colour),
        _ => 1,
    };
    (context.looks.team)(entry).map_or(colour(COLOURS.text), |row| colour(row.colour))
}

/// The header: the heading, the line under it, and the pressed icon at the
/// right. Returns whether the icon was pressed.
fn header(ui: &mut Ui) -> bool {
    let (bar, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), HEADER_POINTS),
        Sense::hover(),
    );
    let mut pressed = false;
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(bar)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| {
            pressed = icon_button(ui, true).clicked();
            ui.add_space(ITEM_SPACING_POINTS);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                ui.label(RichText::new(text(&HEADING)).heading());
                ui.label(muted(text(&BEFORE_TECHS)));
            });
        },
    );
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    pressed
}

/// Small muted text.
fn muted(words: impl Into<String>) -> RichText {
    RichText::new(words)
        .text_style(TextStyle::Small)
        .color(colour(COLOURS.muted_text))
}

/// The list of kinds, by tier: one stop, whose items the arrow keys move
/// between. The current item is the chosen kind.
fn list(
    ui: &mut Ui,
    state: &mut State,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
    opening: bool,
) {
    let rect = ui.max_rect();
    ui.painter()
        .rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.background));
    let inner = rect.shrink(ITEM_SPACING_POINTS / 2.0);
    let mut inner_ui = ui.new_child(UiBuilder::new().max_rect(inner));
    inner_ui.set_clip_rect(inner.intersect(ui.clip_rect()));
    ScrollArea::vertical()
        .id_salt("units_list")
        .auto_shrink([false, false])
        .show(&mut inner_ui, |ui| {
            let mut tier_shown = 0;
            for (index, row) in packs().iter().enumerate() {
                if row.tier != tier_shown {
                    tier_shown = row.tier;
                    ui.add_space(ITEM_SPACING_POINTS / 2.0);
                    ui.label(muted(fill(&TIER, &[(NUMBER, &row.tier.to_string())])));
                }
                let chosen = index == state.list.current();
                let response = state.list.item(
                    ui,
                    index,
                    UnitKind::COUNT,
                    GroupAxis::Vertical,
                    |ui, sense| list_item(ui, sense, row.kind, chosen, looks, fill_colour),
                );
                if chosen && opening {
                    // Section 10.15: focus starts on the list, on the chosen
                    // kind. The router's own start does not reach a dialog
                    // in the frame it first appears.
                    response.request_focus();
                }
            }
        });
}

/// One item of the list: the kind's shape and name; the chosen kind is
/// drawn raised with an outline in the text colour.
fn list_item(
    ui: &mut Ui,
    sense: Sense,
    kind: UnitKind,
    chosen: bool,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
) -> Response {
    let height = crate::base::theme::CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS / 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), sense);
    let name = kind_name(kind);
    response.widget_info(|| WidgetInfo::selected(Role::ListItem, true, chosen, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if chosen {
            painter.rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.raised));
            painter.rect_stroke(
                rect,
                CORNER_RADIUS_POINTS,
                Stroke::new(OUTLINE_POINTS, colour(COLOURS.text)),
                StrokeKind::Inside,
            );
        }
        let icon = Rect::from_center_size(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            Vec2::splat(crate::base::theme::BODY_POINTS),
        );
        crate::base::pieces::paint_kind_icon(painter, icon, &(looks.kind)(kind), fill_colour);
        painter.text(
            egui::pos2(rect.left() + 40.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
    }
    response
}

/// The chosen kind's details, scrolling where they do not fit: one stop,
/// which Up and Down scroll while it has focus.
fn details(
    ui: &mut Ui,
    state: &mut State,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
) {
    let kind = state.chosen();
    if state.shown != Some(kind) {
        state.shown = Some(kind);
        state.offset = 0.0;
    }
    let rect = ui.max_rect();
    let id = ui.scope_id().with("units_details");
    let ctx = ui.ctx().clone();
    let mut wanted = None;
    if ctx.memory(|memory| memory.has_focus(id)) {
        let filter = EventFilter {
            vertical_arrows: true,
            ..EventFilter::default()
        };
        ctx.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
        let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let mut offset = state.offset;
        if take(Key::ArrowUp) {
            offset -= KEY_SCROLL_POINTS;
        }
        if take(Key::ArrowDown) {
            offset += KEY_SCROLL_POINTS;
        }
        if offset != state.offset {
            wanted = Some(offset.clamp(0.0, state.max_offset));
        }
    }
    let stop = ui.interact(rect, id, Sense::focusable_noninteractive());
    let label = fill(&ABOUT, &[(NAME, kind_name(kind))]);
    stop.widget_info(|| WidgetInfo::labeled(Role::ScrollView, true, &label));
    let mut scroll = ScrollArea::vertical()
        .id_salt(("units_details_scroll", kind as u8))
        .auto_shrink([false, false]);
    if let Some(offset) = wanted {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    let output = scroll.show(ui, |ui| {
        ui.set_width(ui.available_width());
        detail_body(ui, kind, looks, fill_colour);
    });
    state.offset = output.state.clamped_offset().y;
    state.max_offset = (output.content_size.y - output.inner_rect.height()).max(0.0);
}

/// What the details hold, top to bottom (section 10.15, "Contents").
fn detail_body(
    ui: &mut Ui,
    kind: UnitKind,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
) {
    let row = pack(kind);
    ui.horizontal(|ui| {
        kind_icon(ui, looks, kind, fill_colour);
        ui.label(RichText::new(kind_name(kind)).heading());
    });
    ui.label(muted(fill(
        &PACK_LINE,
        &[
            ("PACK", pack_name(kind)),
            ("COUNT", &unit_count(kind)),
            (NUMBER, &row.cost.to_string()),
            ("TIER", &row.tier.to_string()),
        ],
    )));
    ui.add_space(ITEM_SPACING_POINTS);
    ui.label(summary(kind));
    ui.label(muted(playstyle(kind)));
    divider(ui);
    ui.label(text(&STATS));
    stats(ui, "units_stats", kind, &[]);
    divider(ui);
    ui.horizontal_wrapped(|ui| {
        ui.label(text(&RANGE));
        ui.label(muted(text(&RANGE_NOTE)));
    });
    range_chart(ui, kind);
    divider(ui);
    ui.label(text(&TECHS));
    for &tech in techs_for(kind) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tech_name(tech)).text_style(TextStyle::Small));
            ui.label(muted(tech_effect(tech)));
        });
    }
}

/// A thin line between parts of the details.
fn divider(ui: &mut Ui) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, colour(DIVIDER));
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
}

/// The kinds in the order of the range chart: by range, then in the order
/// of section 12.2.
pub(crate) fn range_order() -> Vec<UnitKind> {
    let mut kinds: Vec<(usize, UnitKind)> = packs()
        .iter()
        .enumerate()
        .map(|(index, row)| (index, row.kind))
        .collect();
    kinds.sort_by_key(|&(index, kind)| (unit_stats(kind).range, index));
    kinds.into_iter().map(|(_, kind)| kind).collect()
}

/// The range chart: one row per kind, a bar as long as its range on one
/// scale, the chosen kind in the accent colour, and the part closer than a
/// kind's minimum range as a dashed outline without fill (R11.4).
fn range_chart(ui: &mut Ui, chosen: UnitKind) {
    let kinds = range_order();
    let longest = kinds
        .iter()
        .map(|&kind| unit_stats(kind).range)
        .max()
        .unwrap_or(Fx::ONE);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, CHART_ROW_POINTS * kinds.len() as f32),
        Sense::hover(),
    );
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    let small = font(&TextStyle::Small);
    let label_width = kinds
        .iter()
        .map(|&kind| {
            painter
                .layout_no_wrap(kind_name(kind).to_string(), small.clone(), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    let number_width = painter
        .layout_no_wrap(number(longest), small.clone(), Color32::WHITE)
        .size()
        .x;
    let bar_left = rect.left() + label_width + ITEM_SPACING_POINTS;
    let bar_room = (rect.right() - bar_left - number_width - ITEM_SPACING_POINTS).max(0.0);
    let scale = |value: Fx| bar_room * (value.raw() as f32 / longest.raw().max(1) as f32);
    for (index, &kind) in kinds.iter().enumerate() {
        let stats = unit_stats(kind);
        let top = rect.top() + CHART_ROW_POINTS * index as f32;
        let middle = top + CHART_ROW_POINTS / 2.0;
        let ink = if kind == chosen {
            colour(COLOURS.accent)
        } else {
            colour(COLOURS.muted_text)
        };
        painter.text(
            egui::pos2(bar_left - ITEM_SPACING_POINTS, middle),
            Align2::RIGHT_CENTER,
            kind_name(kind),
            small.clone(),
            ink,
        );
        let bar = Rect::from_min_max(
            egui::pos2(bar_left, top + 3.0),
            egui::pos2(bar_left + scale(stats.range), top + CHART_ROW_POINTS - 3.0),
        );
        let dead = scale(stats.min_range);
        let solid = Rect::from_min_max(egui::pos2(bar.left() + dead, bar.top()), bar.max);
        painter.rect_filled(solid, 2, ink);
        if dead > 0.0 {
            let outline = Rect::from_min_max(bar.min, egui::pos2(bar.left() + dead, bar.bottom()));
            let corners = [
                outline.left_top(),
                outline.right_top(),
                outline.right_bottom(),
                outline.left_bottom(),
                outline.left_top(),
            ];
            painter.extend(Shape::dashed_line(
                &corners,
                Stroke::new(1.0, ink),
                3.0,
                2.0,
            ));
        }
        painter.text(
            egui::pos2(bar.right() + ITEM_SPACING_POINTS / 2.0, middle),
            Align2::LEFT_CENTER,
            number(stats.range),
            small.clone(),
            ink,
        );
    }
}

/// A kind's one-line summary (section 10.15), also shown in the shop's
/// stat block (section 10.5).
pub(crate) fn summary(kind: UnitKind) -> &'static str {
    text(&SUMMARIES[packs().iter().position(|row| row.kind == kind).unwrap_or(0)])
}

/// A kind's playstyle (section 10.15).
fn playstyle(kind: UnitKind) -> &'static str {
    text(&PLAYSTYLES[packs().iter().position(|row| row.kind == kind).unwrap_or(0)])
}

// ---------------------------------------------------------------------------
// The text table.
// ---------------------------------------------------------------------------

const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// The icon's name, its tooltip.
pub const ICON: TextEntry = entry("units.icon", "Units");
/// The guide's heading.
pub const HEADING: TextEntry = entry("units.heading", "Units");
/// The line beside the heading.
pub const BEFORE_TECHS: TextEntry = entry("units.before_techs", "Every kind, before techs");
/// The heading of a tier in the list.
pub const TIER: TextEntry = entry("units.tier", "Tier N");
/// The name of the details, for the accessibility checks.
pub const ABOUT: TextEntry = entry("units.about", "About NAME");
/// The line under the kind's name.
pub const PACK_LINE: TextEntry = entry("units.pack_line", "PACK pack · COUNT · N gold · tier TIER");
/// The heading of the stats.
pub const STATS: TextEntry = entry("units.stats", "Stats");
/// The heading of the range chart.
pub const RANGE: TextEntry = entry("units.range", "Range");
/// The line beside it.
pub const RANGE_NOTE: TextEntry = entry(
    "units.range_note",
    "against every kind; the dashed part is too close to fire at",
);
/// The heading of the techs.
pub const TECHS: TextEntry = entry("units.techs", "Techs");

/// Each kind's one-line summary, in the order of section 12.2.
pub const SUMMARIES: [TextEntry; UnitKind::COUNT] = [
    entry(
        "units.summary.chaff",
        "A cheap melee swarm: bodies that soak the enemy's big hits.",
    ),
    entry(
        "units.summary.skirmisher",
        "A ranged screen: cheap bodies with modest chip damage.",
    ),
    entry(
        "units.summary.scout",
        "The fastest unit: fragile, with hard-hitting but slow shots.",
    ),
    entry(
        "units.summary.sniper",
        "One fragile unit with a huge single shot at extreme range.",
    ),
    entry(
        "units.summary.striker",
        "The main ranged damage: steady, hard-hitting shots and no armour.",
    ),
    entry(
        "units.summary.bruiser",
        "Sturdy melee whose splash clears swarms.",
    ),
    entry(
        "units.summary.sentinel",
        "The wall: the most HP and armour, and little damage.",
    ),
    entry(
        "units.summary.ranger",
        "Long-range laser fire from behind the tanks.",
    ),
    entry(
        "units.summary.dragoon",
        "An armoured frontline unit that shoots back.",
    ),
    entry(
        "units.summary.berserker",
        "Melee that attacks faster the more it is hurt.",
    ),
    entry(
        "units.summary.interceptor",
        "Shoots down rockets; otherwise a moderate ranged unit.",
    ),
    entry(
        "units.summary.artillery",
        "Slow rockets with a large splash: crushes clumps, helpless up close.",
    ),
    entry(
        "units.summary.shield",
        "Projects a barrier that stops shots aimed at the units inside it.",
    ),
];

/// Each kind's playstyle, in the order of section 12.2.
pub const PLAYSTYLES: [TextEntry; UnitKind::COUNT] = [
    entry(
        "units.play.chaff",
        "Eighteen units for 100 gold. A heavy shot that kills one Chaff is mostly wasted, so Chaff in front protect your expensive units. Armour stops their small hits, and splash melts them.",
    ),
    entry(
        "units.play.skirmisher",
        "Twelve light gunners that stand just behind the frontline, adding bodies and damage. Their range is short for a ranged unit, so where you place them matters. Armour shrugs off their hits, and splash melts them.",
    ),
    entry(
        "units.play.scout",
        "Scouts arrive before anything else and punish swarms and lone ranged units. They are fragile, so splash and steady fire take them apart quickly.",
    ),
    entry(
        "units.play.sniper",
        "A Sniper's shot threatens even armoured targets from 500 away, but it cannot fire at anything closer than 150. Screen it with a frontline or Chaff; two or three behind a line add up fast. Fast melee and splash are its counters.",
    ),
    entry(
        "units.play.striker",
        "The backbone of a ranged army. Strikers deal the most sustained damage of tier 2, and their large hits cut through armour better than most. With no armour of their own they need a frontline in front of them.",
    ),
    entry(
        "units.play.bruiser",
        "Bruisers hold a line, and their splash shreds groups of small units. They hit harder than Sentinels but take less punishment. Cleave makes their splash ignore armour; Charge doubles their first blow after a long run.",
    ),
    entry(
        "units.play.sentinel",
        "Put Sentinels in front so the enemy spends its fire on them. Small hits barely scratch them; heavy hits such as Strikers' and Snipers' wear them down. Taunt Aura pulls nearby enemies onto them, and Barrier shields the units behind.",
    ),
    entry(
        "units.play.ranger",
        "Rangers outrange most units and add up damage over a long fight, best when they hold still (Entrench). Armour blunts their moderate hits, so pair them with heavier damage or take Pierce. Keep them behind a frontline.",
    ),
    entry(
        "units.play.dragoon",
        "Dragoons tank like a lighter Sentinel and still fire at medium range. Their armour makes them strong against moderate ranged fire such as Rangers'; heavy hits and Snipers are their problem. Fortify makes them tougher still.",
    ),
    entry(
        "units.play.berserker",
        "Berserkers grow more dangerous as they lose HP and are fastest close to death. Send them into the enemy's line: Lifesteal keeps them going, Unstoppable catches units that run, and Death Throes punishes enemies that kill them up close.",
    ),
    entry(
        "units.play.interceptor",
        "Interceptors are the answer to Artillery: they shoot its rockets out of the air. Against an army without rockets they are an ordinary ranged unit. Flak Burst turns a downed rocket against the units around where it fell.",
    ),
    entry(
        "units.play.artillery",
        "Artillery wrecks swarms and packed armies from far away, but cannot fire at anything closer than 150. Keep it well back behind a frontline. Fast melee that closes the gap, and Interceptors, are its counters.",
    ),
    entry(
        "units.play.shield",
        "A Shield's barrier absorbs bullets, lasers and rockets until its barrier HP runs out, which makes it the counter to ranged armies. Melee walks straight through the barrier, and steady fire drains it. Fortress Mode turns it into a huge anchor that never moves.",
    ),
];

/// The guide's part of the text table.
pub const TEXT: &[TextEntry] = &[
    ICON,
    HEADING,
    BEFORE_TECHS,
    TIER,
    ABOUT,
    PACK_LINE,
    STATS,
    RANGE,
    RANGE_NOTE,
    TECHS,
    SUMMARIES[0],
    SUMMARIES[1],
    SUMMARIES[2],
    SUMMARIES[3],
    SUMMARIES[4],
    SUMMARIES[5],
    SUMMARIES[6],
    SUMMARIES[7],
    SUMMARIES[8],
    SUMMARIES[9],
    SUMMARIES[10],
    SUMMARIES[11],
    SUMMARIES[12],
    PLAYSTYLES[0],
    PLAYSTYLES[1],
    PLAYSTYLES[2],
    PLAYSTYLES[3],
    PLAYSTYLES[4],
    PLAYSTYLES[5],
    PLAYSTYLES[6],
    PLAYSTYLES[7],
    PLAYSTYLES[8],
    PLAYSTYLES[9],
    PLAYSTYLES[10],
    PLAYSTYLES[11],
    PLAYSTYLES[12],
];
