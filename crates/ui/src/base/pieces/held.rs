//! The reinforcement cards a player holds (SPECS.md section 20.10, "Held
//! cards"; A223, P71.2, P71.4, P71.5, P71.14): a row of small tiles, one a
//! card, that open their card; and the Reinforcements icon, which opens the
//! list of all the player's cards.
//!
//! They stand beside the names of the match top bar and in the rows of the
//! standings list.

use egui::accesskit::Role;
use egui::{
    Align, Align2, Color32, Id, Layout, Painter, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo,
};
use session::view::MatchView;
use sim::data::{CardCost, card_row};
use sim::{HeldCard, Slot};

use super::{
    HELD_CARD, HELD_COUNT, HELD_LIST, HELD_ROUND, HELD_TAKEN, HELD_TILE, Looks, NAME, NUMBER,
    REINFORCEMENTS, fill, outline_stroke, pack_name, paint_kind_icon, small_muted, team_swatch,
    text_width, thousands,
};
use crate::base::card_icons::paint_category;
use crate::base::card_texts::{
    CATEGORY_KIND, FREE, PER_PACK, card_name, card_text, category_name, offered_name, variant_kind,
};
use crate::base::context::text;
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, ITEM_SPACING_POINTS, colour, font, paint_control_box,
};

/// The height of a tile and of the icon, and the space between two tiles,
/// in points (the mockups).
pub(crate) const TILE_HEIGHT: f32 = 26.0;
const TILE_GAP: f32 = 3.0;
/// The width of a tile with the category's icon alone, and of one with a
/// kind's shape before it.
const TILE_WIDTH: f32 = 26.0;
const TILE_WIDTH_WITH_KIND: f32 = 46.0;
/// The side of the category's icon and of the kind's shape in a tile.
const CATEGORY_SIDE: f32 = 14.0;
const KIND_SIDE: f32 = 16.0;
/// The width of the Reinforcements icon with its number.
pub(super) const ICON_WIDTH: f32 = 46.0;
/// How many tiles a row holds, the newest; a tile before them counts the
/// rest (P71.4).
const NEWEST: usize = 8;
/// The width of a card's box and of a column of the list.
const CARD_WIDTH: f32 = 280.0;
const LIST_WIDTH: f32 = 420.0;
/// How high one card of the list is taken to be, at most, when the columns
/// are counted.
const LIST_ROW: f32 = 58.0;

/// Whose cards are shown.
#[derive(Clone, Copy)]
pub(super) struct Holder<'a> {
    /// The player's name.
    pub(super) name: &'a str,
    /// Their team entry.
    pub(super) entry: u8,
    /// Their cards, in the order taken.
    pub(super) cards: &'a [HeldCard],
}

/// How the cards of a player are drawn.
#[derive(Clone, Copy)]
pub(crate) struct Style<'a> {
    /// Where shapes and swatches come from.
    pub(crate) looks: &'a Looks,
    /// How strong the teams' patterns are.
    pub(crate) weight: settings::TeamPatterns,
}

/// The kind a card's tile shows: the one it was drawn with or chosen for,
/// or the one a variant changes.
fn kind_of(held: &HeldCard) -> Option<sim::UnitKind> {
    held.kind.or_else(|| variant_kind(held.card))
}

fn tile_width(held: &HeldCard) -> f32 {
    if kind_of(held).is_some() {
        TILE_WIDTH_WITH_KIND
    } else {
        TILE_WIDTH
    }
}

/// The cards of the player in `slot`: of the local player `own`, where the
/// screen says what they hold, as the Build screen's draft leaves them.
pub(super) fn cards_of<'a>(
    view: &'a MatchView<'_>,
    slot: Slot,
    own: Option<&'a [HeldCard]>,
) -> &'a [HeldCard] {
    if slot == view.local_slot
        && let Some(own) = own
    {
        return own;
    }
    let player = view.state.player(slot);
    player.map_or(&[], |player| &player.cards)
}

/// The cards a row shows as tiles, and how many it leaves to the tile
/// before them.
fn newest(cards: &[HeldCard]) -> (usize, &[HeldCard]) {
    let rest = cards.len().saturating_sub(NEWEST);
    (rest, &cards[rest..])
}

/// The width of a player's row of tiles; 0 without a card.
pub(super) fn row_width(cards: &[HeldCard]) -> f32 {
    let (rest, shown) = newest(cards);
    let more = if rest > 0 {
        TILE_WIDTH_WITH_KIND + TILE_GAP
    } else {
        0.0
    };
    let tiles: f32 = shown.iter().map(|held| tile_width(held) + TILE_GAP).sum();
    (more + tiles - TILE_GAP).max(0.0)
}

/// The card's name, as "Improved Rangers".
fn name_of(held: &HeldCard) -> String {
    let template = card_row(held.card).is_template();
    offered_name(&sim::OfferedCard {
        card: held.card,
        kind: held.kind.filter(|_| template),
    })
}

/// The card's category, with the kind chosen for it or that its name leaves
/// unsaid, as "Variants · Rangers".
fn category_of(held: &HeldCard) -> String {
    let row = card_row(held.card);
    let category = category_name(row.category);
    let chosen = held.kind.filter(|_| !row.is_template());
    match chosen.or_else(|| variant_kind(held.card)) {
        Some(kind) => fill(
            &CATEGORY_KIND,
            &[("CATEGORY", category), ("KIND", pack_name(kind))],
        ),
        None => category.to_string(),
    }
}

/// What a card costs, as its row says: a bare number, "Free", or for
/// Veteran, whose cost counts packs, its share of a pack's cost.
pub(crate) fn cost_of(card: sim::data::Card) -> String {
    match card_row(card).cost {
        CardCost::Gold(0) => text(&FREE).to_string(),
        CardCost::Gold(gold) => thousands(gold.into()),
        CardCost::PerPackOfKind { n, d } => {
            fill(&PER_PACK, &[(NUMBER, &(100 * n / d.max(1)).to_string())])
        }
    }
}

/// Opens `add` as a tooltip of `response` while the pointer rests on it or
/// it has the keyboard's focus (R11.7).
fn open(response: &Response, width: f32, add: impl FnOnce(&mut Ui)) {
    let focused = response.has_focus() && focus::ring_shown(&response.ctx);
    let mut tooltip = egui::Tooltip::for_widget(response);
    let open = focused || response.hovered();
    tooltip.popup = tooltip.popup.open(open).width(width);
    tooltip.show(|ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// The box of a tile or of the icon.
fn paint_box(painter: &Painter, rect: Rect, response: &Response) {
    let outline = if response.hovered() || response.has_focus() {
        colour(COLOURS.text)
    } else {
        colour(CONTROL_OUTLINE)
    };
    paint_control_box(
        painter,
        rect,
        colour(COLOURS.raised),
        Stroke::new(1.0, outline),
    );
}

/// The tile of a card in `rect`, without its box: the icon of its category,
/// after the kind's shape for a card about one kind.
fn paint_tile(painter: &Painter, rect: Rect, held: &HeldCard, looks: &Looks, ink: Color32) {
    let mut centre = egui::pos2(rect.left() + TILE_WIDTH / 2.0, rect.center().y);
    if let Some(kind) = kind_of(held) {
        let shape = Rect::from_center_size(centre, Vec2::splat(KIND_SIDE));
        paint_kind_icon(painter, shape, &(looks.kind)(kind), ink);
        centre.x += TILE_WIDTH_WITH_KIND - TILE_WIDTH;
    }
    let icon = Rect::from_center_size(centre, Vec2::splat(CATEGORY_SIDE));
    let category = card_row(held.card).category;
    paint_category(painter, icon, category, colour(COLOURS.text));
}

/// The colour a player's shapes are drawn in.
fn ink_of(looks: &Looks, entry: u8) -> Color32 {
    (looks.team)(entry).map_or(colour(COLOURS.text), |team| colour(team.colour))
}

/// A held card, opened: the kind's shape, the name and the cost; the
/// category; the text; and the round it was taken in.
fn card_box(ui: &mut Ui, looks: &Looks, entry: u8, held: &HeldCard) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.horizontal(|ui| {
        if let Some(kind) = kind_of(held) {
            let _ = super::kind_icon(ui, looks, kind, ink_of(looks, entry));
        }
        ui.label(name_of(held));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(cost_of(held.card));
        });
    });
    ui.label(small_muted(category_of(held)));
    ui.label(egui::RichText::new(card_text(held.card)).text_style(TextStyle::Small));
    let round = fill(&HELD_TAKEN, &[(NUMBER, &held.round.to_string())]);
    ui.label(small_muted(round));
}

/// The list of all of a player's cards.
fn card_list(ui: &mut Ui, style: Style<'_>, holder: Holder<'_>, columns: usize) {
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.horizontal(|ui| {
        let _ = team_swatch(ui, style.looks, holder.entry, style.weight);
        ui.label(holder.name);
        ui.label(small_muted(text(&REINFORCEMENTS)));
    });
    let ink = ink_of(style.looks, holder.entry);
    let per_column = holder.cards.len().div_ceil(columns).max(1);
    ui.horizontal_top(|ui| {
        for column in holder.cards.chunks(per_column) {
            ui.vertical(|ui| {
                ui.set_width(LIST_WIDTH);
                for held in column {
                    list_row(ui, style.looks, ink, held);
                }
            });
        }
    });
}

/// One card of the list: its tile, its name and round, its cost, and its
/// text under them.
fn list_row(ui: &mut Ui, looks: &Looks, ink: Color32, held: &HeldCard) {
    ui.horizontal_top(|ui| {
        let size = egui::vec2(TILE_WIDTH_WITH_KIND, TILE_HEIGHT);
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        let tile = Rect::from_min_max(
            egui::pos2(place.right() - tile_width(held), place.top()),
            place.max,
        );
        paint_control_box(
            ui.painter(),
            tile,
            colour(COLOURS.raised),
            Stroke::new(1.0, colour(CONTROL_OUTLINE)),
        );
        paint_tile(ui.painter(), tile, held, looks, ink);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(name_of(held));
                let round = fill(&HELD_ROUND, &[(NUMBER, &held.round.to_string())]);
                ui.label(small_muted(round));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(cost_of(held.card));
                });
            });
            ui.label(egui::RichText::new(card_text(held.card)).text_style(TextStyle::Small));
        });
    });
}

/// Opens the list of all the player's cards from `response`.
fn open_list(response: &Response, style: Style<'_>, holder: Holder<'_>) {
    let room = (response.ctx.content_rect().height() - 120.0).max(LIST_ROW);
    let most = (room / LIST_ROW).floor().max(1.0) as usize;
    let columns = holder.cards.len().div_ceil(most).max(1);
    let width = LIST_WIDTH * columns as f32 + ITEM_SPACING_POINTS * (columns - 1) as f32;
    open(response, width, |ui| card_list(ui, style, holder, columns));
}

/// The name of the control that opens the list, for a screen reader.
fn list_name(holder: Holder<'_>) -> String {
    let count = holder.cards.len().to_string();
    fill(&HELD_LIST, &[(NAME, holder.name), (NUMBER, &count)])
}

/// The player's cards as a row of tiles, one stop in the order of Tab: the
/// newest eight in the order taken, after a tile that counts the rest and
/// opens the list. `salt` tells the rows of one frame apart. Adds nothing
/// for a player without a card.
pub(super) fn held_row(ui: &mut Ui, style: Style<'_>, holder: Holder<'_>, salt: Id) {
    if holder.cards.is_empty() {
        return;
    }
    let (rest, shown) = newest(holder.cards);
    let stops = shown.len() + usize::from(rest > 0);
    let ink = ink_of(style.looks, holder.entry);
    let group_id = salt.with("held_cards");
    let kept = ui.data(|data| data.get_temp::<Group>(group_id));
    // The newest card is where Tab lands first.
    let mut group = kept.unwrap_or(Group::starting_at(stops - 1));
    let size = egui::vec2(row_width(holder.cards), TILE_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = TILE_GAP;
        ui.push_id(group_id, |ui| {
            if rest > 0 {
                let words = fill(&HELD_COUNT, &[(NUMBER, &rest.to_string())]);
                let response = group.item(ui, 0, stops, GroupAxis::Horizontal, |ui, sense| {
                    let size = egui::vec2(TILE_WIDTH_WITH_KIND, TILE_HEIGHT);
                    let (rect, response) = ui.allocate_exact_size(size, sense);
                    paint_box(ui.painter(), rect, &response);
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        &words,
                        font(&TextStyle::Small),
                        colour(COLOURS.text),
                    );
                    response
                });
                response.widget_info(|| WidgetInfo::labeled(Role::Button, true, list_name(holder)));
                open_list(&response, style, holder);
            }
            for (index, held) in shown.iter().enumerate() {
                let index = index + usize::from(rest > 0);
                let response = group.item(ui, index, stops, GroupAxis::Horizontal, |ui, sense| {
                    let size = egui::vec2(tile_width(held), TILE_HEIGHT);
                    let (rect, response) = ui.allocate_exact_size(size, sense);
                    paint_box(ui.painter(), rect, &response);
                    paint_tile(ui.painter(), rect, held, style.looks, ink);
                    response
                });
                response.widget_info(|| {
                    let round = held.round.to_string();
                    let words = fill(&HELD_TILE, &[(NAME, &name_of(held)), (NUMBER, &round)]);
                    WidgetInfo::labeled(Role::Button, true, words)
                });
                open(&response, CARD_WIDTH, |ui| {
                    card_box(ui, style.looks, holder.entry, held);
                });
            }
        });
    });
    ui.data_mut(|data| data.insert_temp(group_id, group));
}

/// The Reinforcements icon: two cards and how many the player holds; it
/// opens the list of them. Adds nothing for a player without a card.
pub(super) fn held_icon(ui: &mut Ui, style: Style<'_>, holder: Holder<'_>) {
    if holder.cards.is_empty() {
        return;
    }
    let size = egui::vec2(ICON_WIDTH, TILE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, list_name(holder)));
    focus::scroll_into_view(&response);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        paint_box(painter, rect, &response);
        for (x, y) in [(12.0, 5.0), (7.0, 8.0)] {
            let card = Rect::from_min_size(rect.min + egui::vec2(x, y), egui::vec2(10.0, 13.0));
            painter.rect(
                card,
                1.5,
                colour(COLOURS.raised),
                outline_stroke(COLOURS.text),
                StrokeKind::Middle,
            );
        }
        painter.text(
            egui::pos2(rect.left() + 33.0, rect.center().y),
            Align2::CENTER_CENTER,
            holder.cards.len(),
            font(&TextStyle::Small),
            colour(COLOURS.text),
        );
    }
    open_list(&response, style, holder);
}

/// The width [`held_icon_of`] takes for the player in `slot`: 0 for one
/// without a card.
pub(crate) fn held_icon_width(view: &MatchView<'_>, slot: Slot) -> f32 {
    if cards_of(view, slot, None).is_empty() {
        0.0
    } else {
        ICON_WIDTH
    }
}

/// The icon of the player in `slot`, as the match state has their cards.
pub(crate) fn held_icon_of(ui: &mut Ui, style: Style<'_>, view: &MatchView<'_>, slot: Slot) {
    let holder = Holder {
        name: &super::match_name(view, slot),
        entry: super::match_entry(view, slot),
        cards: cards_of(view, slot, None),
    };
    held_icon(ui, style, holder);
}

/// The info box's tile of a variant (section 20.10, "Held cards"), in
/// `rect`: the category's icon, the card's name and the word "Card".
pub(crate) fn variant_tile(
    ui: &mut Ui,
    sense: Sense,
    rect: Rect,
    looks: &Looks,
    entry: u8,
    held: &HeldCard,
) -> Response {
    let response = ui.allocate_rect(rect, sense);
    let name = card_name(held.card);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let painter = ui.painter();
    paint_box(painter, rect, &response);
    let icon = Rect::from_center_size(
        egui::pos2(rect.left() + rect.height() / 2.0, rect.center().y),
        Vec2::splat(CATEGORY_SIDE),
    );
    paint_category(
        painter,
        icon,
        card_row(held.card).category,
        colour(COLOURS.text),
    );
    let small = || font(&TextStyle::Small);
    painter.text(
        egui::pos2(rect.left() + rect.height(), rect.center().y),
        Align2::LEFT_CENTER,
        name,
        small(),
        colour(COLOURS.text),
    );
    painter.text(
        egui::pos2(rect.right() - ITEM_SPACING_POINTS, rect.center().y),
        Align2::RIGHT_CENTER,
        text(&HELD_CARD),
        small(),
        colour(COLOURS.muted_text),
    );
    open(&response, CARD_WIDTH, |ui| card_box(ui, looks, entry, held));
    response
}

/// How wide the names and standings of the top bar are with nothing of the
/// cards: `names` are each player's name and LP or points.
pub(super) fn strip_width(ui: &Ui, names: &[(String, String)]) -> f32 {
    names
        .iter()
        .map(|(name, standing)| {
            text_width(ui, name, font(&TextStyle::Body))
                + text_width(ui, standing, font(&TextStyle::Body))
                + super::BODY_POINTS
                + ITEM_SPACING_POINTS * 6.0
        })
        .sum()
}
