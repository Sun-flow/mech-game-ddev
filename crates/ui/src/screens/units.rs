//! The Units guide (SPECS.md section 10.15): every unit kind's stats, its
//! range against the other kinds and how it is played, behind one icon.
//!
//! Added for the first playtest (brief B0.6, finding F1). The guide is a
//! panel the router opens over the main menu, the escape menu or the Build
//! screen when their Units icon is pressed ([`units_icon_button`]); its own icon,
//! drawn pressed in at its top right, and Escape close it. What it shows
//! comes from the data tables of section 12 and from the texts below, never
//! from the match: the stats are each kind's before techs (Q234). The
//! one-line summary of each kind is also the shop's (section 10.5).
//!
//! Its second page, Cards (section 20.10, P71.17), is in `cards.rs`.

mod cards;
#[cfg(test)]
mod tests;

use egui::{
    Align, Align2, Area, Color32, EventFilter, Id, Key, Layout, Margin, Modifiers, Order, Painter,
    Rect, Response, RichText, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    UiBuilder, UiKind, Vec2, WidgetInfo,
};
use session::view::Place;
use sim::data::{CardCategory, pack, packs, techs_for, unit_stats};
use sim::{Fx, UnitKind};

use crate::base::card_texts::category_name;
use crate::base::context::{ScreenContext, text};
use crate::base::controls::choice_button;
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    ICON_BUTTON_POINTS, NAME, NUMBER, divider, fill, kind_icon, kind_name, number, pack_name,
    small_muted, units_icon_button,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CORNER_RADIUS_POINTS, DIVIDER, ITEM_SPACING_POINTS, OUTLINE_POINTS,
    PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font, panel_frame,
};
use crate::screens::build::{
    EACH_THRALL, stat_meanings, stats, tech_effect, tech_name, unit_count,
};

/// What the guide keeps from one frame to the next, and from one opening to
/// the next until the game closes: the page shown, the chosen kind
/// and the chosen category of cards, and how far the right column is
/// scrolled.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The buttons "Units" and "Cards"; the current one's page is shown.
    pages: Group,
    /// The list of categories of the page Cards; its current item is the
    /// chosen one.
    categories: Group,
    /// The list of kinds; its current item is the chosen kind, Chaff at
    /// first (Q232).
    list: Group,
    /// What the right column showed last, to scroll something newly chosen
    /// back to its top.
    shown: Option<Subject>,
    /// How far the right column is scrolled, in points, as last drawn.
    offset: f32,
    /// The most it can be scrolled, as last drawn.
    max_offset: f32,
}

/// What the right column is about.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Subject {
    /// A kind, on the page Units.
    Kind(UnitKind),
    /// A category, on the page Cards.
    Cards(CardCategory),
}

impl State {
    /// Whether the page Cards is shown.
    fn on_cards(&self) -> bool {
        self.pages.current() == 1
    }

    /// What the right column is about: the chosen kind or category.
    fn subject(&self) -> Subject {
        if self.on_cards() {
            Subject::Cards(cards::category_at(self.categories.current()))
        } else {
            Subject::Kind(self.chosen())
        }
    }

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

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// Shows the guide for one frame, over whatever opened it. The router
/// opens it, draws the screen under it without input, and closes it on a
/// press of Escape it did not take.
pub(crate) fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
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
    let frame = panel_frame()
        .stroke(Stroke::new(OUTLINE_POINTS, colour(DIVIDER)))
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
            close = header(ui, state);
            let rest = ui.available_rect_before_wrap();
            let list_width = LIST_POINTS.min(rest.width() * 0.35);
            let list_rect = Rect::from_min_size(rest.min, egui::vec2(list_width, rest.height()));
            let detail_rect = Rect::from_min_max(
                egui::pos2(list_rect.right() + PANEL_MARGIN_POINTS, rest.top()),
                rest.max,
            );
            ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
                if state.on_cards() {
                    cards::list(ui, &mut state.categories, opening);
                } else {
                    list(ui, state, &looks, fill_colour, opening);
                }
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

/// The header: the buttons of the two pages, the line beside them, and the
/// pressed icon at the right. Returns whether the icon was pressed.
fn header(ui: &mut Ui, state: &mut State) -> bool {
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
            pressed = units_icon_button(ui, true).clicked();
            ui.add_space(ITEM_SPACING_POINTS);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                let names = [&HEADING, &CARDS];
                let chosen = state.pages.current();
                for (index, name) in names.into_iter().enumerate() {
                    let id = Id::unique(("units_page", index));
                    let group = &mut state.pages;
                    group.item(ui, index, 2, GroupAxis::Horizontal, |ui, sense| {
                        choice_button(ui, sense, id, text(name), index == chosen)
                    });
                }
                ui.add_space(ITEM_SPACING_POINTS);
                let line = if state.on_cards() {
                    &EVERY_CARD
                } else {
                    &BEFORE_TECHS
                };
                ui.label(small_muted(text(line)));
            });
        },
    );
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    pressed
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
    list_box(ui, "units_list", |ui| {
        let mut tier_shown = 0;
        for (index, row) in packs().iter().enumerate() {
            if row.tier != tier_shown {
                tier_shown = row.tier;
                ui.add_space(ITEM_SPACING_POINTS / 2.0);
                ui.label(small_muted(fill(&TIER, &[(NUMBER, &row.tier.to_string())])));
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

/// The box of the left column, scrolling where its items do not fit.
fn list_box(ui: &mut Ui, salt: &str, add: impl FnOnce(&mut Ui)) {
    let rect = ui.max_rect();
    ui.painter()
        .rect_filled(rect, CORNER_RADIUS_POINTS, colour(COLOURS.background));
    let inner = rect.shrink(ITEM_SPACING_POINTS / 2.0);
    let mut inner_ui = ui.new_child(UiBuilder::new().max_rect(inner));
    inner_ui.set_clip_rect(inner.intersect(ui.clip_rect()));
    ScrollArea::vertical()
        .id_salt(salt)
        .auto_shrink([false, false])
        .show(&mut inner_ui, add);
}

/// One item of the list: the kind's shape and name.
fn list_item(
    ui: &mut Ui,
    sense: Sense,
    kind: UnitKind,
    chosen: bool,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
) -> Response {
    item_box(ui, sense, kind_name(kind), chosen, |painter, icon| {
        crate::base::pieces::paint_kind_icon(painter, icon, &(looks.kind)(kind), fill_colour);
    })
}

/// An item of either page's list: the icon `paint_icon` draws in its square,
/// and the name; the chosen item is drawn raised with an outline in the text
/// colour.
fn item_box(
    ui: &mut Ui,
    sense: Sense,
    name: &str,
    chosen: bool,
    paint_icon: impl FnOnce(&Painter, Rect),
) -> Response {
    let height = crate::base::theme::CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS / 2.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), sense);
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
        paint_icon(painter, icon);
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

/// The right column, about the chosen kind or category, scrolling where it
/// does not fit: one stop, which Up and Down scroll while it has focus.
fn details(
    ui: &mut Ui,
    state: &mut State,
    looks: &crate::base::pieces::Looks,
    fill_colour: Color32,
) {
    let subject = state.subject();
    if state.shown != Some(subject) {
        state.shown = Some(subject);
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
    let name = match subject {
        Subject::Kind(kind) => kind_name(kind),
        Subject::Cards(category) => category_name(category),
    };
    let label = fill(&ABOUT, &[(NAME, name)]);
    stop.widget_info(|| WidgetInfo::labeled(Role::ScrollView, true, &label));
    let mut scroll = ScrollArea::vertical()
        .id_salt(("units_details_scroll", subject))
        .auto_shrink([false, false]);
    if let Some(offset) = wanted {
        scroll = scroll.vertical_scroll_offset(offset);
    }
    let output = scroll.show(ui, |ui| {
        ui.set_width(ui.available_width());
        match subject {
            Subject::Kind(kind) => detail_body(ui, kind, looks, fill_colour),
            Subject::Cards(category) => cards::page(ui, category, looks, fill_colour),
        }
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
    ui.label(small_muted(fill(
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
    ui.label(small_muted(playstyle(kind)));
    divider(ui);
    ui.label(text(&STATS));
    stats(ui, "units_stats", kind, &[]);
    if kind == UnitKind::Summoner {
        // The Thrall has no page of its own (R21.13): its stats stand in a
        // box, so that they read as one group (A238).
        ui.add_space(ITEM_SPACING_POINTS);
        egui::Frame::new()
            .fill(colour(COLOURS.background))
            .stroke(Stroke::new(OUTLINE_POINTS, colour(DIVIDER)))
            .corner_radius(CORNER_RADIUS_POINTS)
            .inner_margin(PANEL_MARGIN_POINTS / 2.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    kind_icon(ui, looks, UnitKind::Thrall, fill_colour);
                    ui.label(text(&EACH_THRALL));
                });
                stats(ui, "units_stats_thrall", UnitKind::Thrall, &[]);
            });
    }
    divider(ui);
    ui.horizontal_wrapped(|ui| {
        ui.label(text(&RANGE));
        ui.label(small_muted(text(&RANGE_NOTE)));
    });
    range_chart(ui, kind);
    divider(ui);
    ui.label(text(&TECHS));
    for &tech in techs_for(kind) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tech_name(tech)).text_style(TextStyle::Small));
            ui.label(small_muted(tech_effect(tech, kind)));
        });
    }
    // All twelve stats, whatever the kind, so that what a stat's card says
    // can be read without a pointer (R18.9).
    divider(ui);
    ui.label(text(&STAT_MEANINGS));
    for (name, means) in stat_meanings() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(name).text_style(TextStyle::Small));
            ui.label(small_muted(means));
        });
    }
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
    let row = packs().iter().position(|row| row.kind == kind);
    row.map_or("", |row| text(&SUMMARIES[row]))
}

/// A kind's playstyle (section 10.15).
fn playstyle(kind: UnitKind) -> &'static str {
    let row = packs().iter().position(|row| row.kind == kind);
    row.map_or("", |row| text(&PLAYSTYLES[row]))
}

// ---------------------------------------------------------------------------
// The text table.
// ---------------------------------------------------------------------------

texts! {
    /// The guide's part of the text table.
    pub(crate) const TEXT;

    /// The button of the page of unit kinds.
    pub(crate) const HEADING: TextEntry = entry("units.heading", "Units");
    /// The button of the page of reinforcement cards (section 20.10).
    pub(crate) const CARDS: TextEntry = entry("units.cards", "Cards");
    /// The line beside the buttons on the page Cards.
    pub(crate) const EVERY_CARD: TextEntry = entry(
        "units.every_card",
        "Every reinforcement card; one is offered from its first round on",
    );
    /// The headings of a card's cost and of the first round it is offered in.
    pub(crate) const CARD_COST: TextEntry = entry("units.card_cost", "Cost");
    pub(crate) const CARD_ROUND: TextEntry = entry("units.card_round", "From round");
    /// The line about each category (P71.17), in the order of section 12.17.
    pub(crate) const CATEGORY_LINES: [TextEntry; 7] = [
        entry(
            "units.category.unit_drops",
            "Packs that land at once, besides those you may buy.",
        ),
        entry(
            "units.category.kind_upgrades",
            "Each is offered for one kind, named with it.",
        ),
        entry(
            "units.category.economy",
            "Gold and lower prices; most pay back over several rounds.",
        ),
        entry(
            "units.category.deployment",
            "More packs, sells and moves, and beacons.",
        ),
        entry("units.category.army_wide", "For every unit you have."),
        entry(
            "units.category.variants",
            "Each changes what one kind does. Offered to everyone, also for a kind you do not own yet.",
        ),
        entry(
            "units.category.tech_and_veterancy",
            "Techs, experience and levels.",
        ),
    ];
    /// The line beside the button on the page Units.
    pub(crate) const BEFORE_TECHS: TextEntry = entry("units.before_techs", "Every kind, before techs");
    /// The heading of a tier in the list.
    pub(crate) const TIER: TextEntry = entry("units.tier", "Tier N");
    /// The name of the details, for the accessibility checks.
    pub(crate) const ABOUT: TextEntry = entry("units.about", "About NAME");
    /// The line under the kind's name.
    pub(crate) const PACK_LINE: TextEntry =
        entry("units.pack_line", "PACK pack · COUNT · N gold · tier TIER");
    /// The heading of the stats.
    pub(crate) const STATS: TextEntry = entry("units.stats", "Stats");
    /// The heading of the range chart.
    pub(crate) const RANGE: TextEntry = entry("units.range", "Range");
    /// The line beside it.
    pub(crate) const RANGE_NOTE: TextEntry = entry(
        "units.range_note",
        "against every kind; the dashed part is too close to fire at",
    );
    /// The heading of the techs.
    pub(crate) const TECHS: TextEntry = entry("units.techs", "Techs");
    /// The heading of the last group: every stat's name and what it means
    /// (R18.9).
    pub(crate) const STAT_MEANINGS: TextEntry =
        entry("units.stat_meanings", "What the stats mean");

    /// Each kind's one-line summary, in the order of section 12.2.
    pub(crate) const SUMMARIES: [TextEntry; UnitKind::COUNT] = [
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
        entry("units.summary.echo", "A slow shot that bursts over an area."),
        entry(
            "units.summary.seeder",
            "Lays ground that slows, burns or freezes; deals no damage itself.",
        ),
        entry(
            "units.summary.artillery",
            "Slow rockets with a large splash: crushes clumps, helpless up close.",
        ),
        entry(
            "units.summary.shield",
            "Projects a barrier that stops shots aimed at the units inside it.",
        ),
        entry(
            "units.summary.summoner",
            "Summons four fighters at once, and four more every seven seconds.",
        ),
    ];

    /// Each kind's playstyle, in the order of section 12.2.
    pub(crate) const PLAYSTYLES: [TextEntry; UnitKind::COUNT] = [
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
            "Scouts arrive before anything else and punish lone ranged units. They are fragile, so swarms, splash and steady fire take them apart quickly.",
        ),
        entry(
            "units.play.sniper",
            "A Sniper's shot lands the instant it fires and threatens even armoured targets from 500 away, but it cannot fire at anything closer than 150. Screen it with a frontline or Chaff; two or three behind a line add up fast. A barrier stops its shot, and fast melee and splash are its counters.",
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
            "Rangers outrange most units and add up damage over a long fight, best when they hold still (Entrench). Each shot passes through the first unit it hits into the one behind it, at 70% of its damage, and Pierce lets it pass through two more. Armour blunts their moderate hits, so pair them with heavier damage. Keep them behind a frontline.",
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
            "Interceptors are the answer to Artillery: they shoot its rockets out of the air. Against an army without rockets they are an ordinary ranged unit. Each rocket one shoots down makes its next shot at a rocket less sure, by 20 points down to 20%, and a rocket it misses flies on. Flak Burst turns a downed rocket against the units around where it fell.",
        ),
        entry(
            "units.play.echo",
            "Clears swarms from behind a front line. Fast units that reach it win.",
        ),
        entry(
            "units.play.seeder",
            "It fights from the middle of your army, ahead of your long-range units and behind your front line. Its ground acts on everyone standing in it, your own units too, so mind where your melee fights.",
        ),
        entry(
            "units.play.artillery",
            "Artillery wrecks swarms and packed armies from far away, but cannot fire at anything closer than 150. Keep it well back behind a frontline. Fast melee that closes the gap, and Interceptors, are its counters.",
        ),
        entry(
            "units.play.shield",
            "A Shield's barrier absorbs bullets, lasers, rockets and Sniper shots until its barrier HP runs out, which makes it the counter to ranged armies. Melee walks straight through the barrier, and steady fire drains it. Fortress Mode turns it into a huge anchor that never moves.",
        ),
        entry(
            "units.play.summoner",
            "Stands behind the line and grows an army the longer the battle lasts. It cannot fight for itself, so anything that reaches it kills it. Its techs choose what its Thralls are for.",
        ),
    ];
}
