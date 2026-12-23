//! The guide's page Cards (SPECS.md section 20.10, "Units guide"; P71.17):
//! every reinforcement card by category, with its text, its cost and the
//! first round it can be offered in, all from section 12.17's table.

use egui::{
    Align, Align2, Color32, Label, Layout, RichText, Sense, TextStyle, Ui, UiBuilder, Vec2,
};
use sim::data::{Card, CardCategory, CardRow, card_row};

use super::{CARD_COST, CARD_ROUND, CATEGORY_LINES, item_box, list_box};
use crate::base::card_icons::paint_category;
use crate::base::card_texts::{card_name, card_text, category_name, variant_kind};
use crate::base::context::text;
use crate::base::focus::{Group, GroupAxis};
use crate::base::pieces::{Looks, cost_of, divider, kind_name, paint_kind_icon, small_muted};
use crate::base::theme::{BODY_POINTS, COLOURS, ITEM_SPACING_POINTS, SMALL_POINTS, colour, font};

/// The categories, in the order of section 12.17.
const CATEGORIES: [CardCategory; 7] = [
    CardCategory::UnitDrop,
    CardCategory::KindUpgrade,
    CardCategory::Economy,
    CardCategory::Deployment,
    CardCategory::ArmyWide,
    CardCategory::Variant,
    CardCategory::TechAndVeterancy,
];

/// The widths of the columns "Cost" and "From round", and of the place of a
/// kind's shape before a card's name, in points.
const COST_POINTS: f32 = 96.0;
const ROUND_POINTS: f32 = 84.0;
const SHAPE_POINTS: f32 = 28.0;

/// The category at `index` of the list.
pub(super) fn category_at(index: usize) -> CardCategory {
    CATEGORIES[index.min(CATEGORIES.len() - 1)]
}

/// The cards of `category`, in the order of section 12.17.
fn cards_of(category: CardCategory) -> impl Iterator<Item = &'static CardRow> {
    Card::ALL
        .into_iter()
        .map(card_row)
        .filter(move |row| row.category == category)
}

/// The list of categories: one stop, whose items the arrow keys move
/// between. The current item is the chosen one.
pub(super) fn list(ui: &mut Ui, group: &mut Group, opening: bool) {
    list_box(ui, "units_categories", |ui| {
        ui.add_space(ITEM_SPACING_POINTS / 2.0);
        for (index, category) in CATEGORIES.into_iter().enumerate() {
            let chosen = index == group.current();
            let count = CATEGORIES.len();
            let response = group.item(ui, index, count, GroupAxis::Vertical, |ui, sense| {
                item_box(
                    ui,
                    sense,
                    category_name(category),
                    chosen,
                    |painter, icon| {
                        paint_category(painter, icon, category, colour(COLOURS.text));
                    },
                )
            });
            ui.painter().text(
                response.rect.right_center() - egui::vec2(ITEM_SPACING_POINTS, 0.0),
                Align2::RIGHT_CENTER,
                cards_of(category).count(),
                font(&TextStyle::Small),
                colour(COLOURS.muted_text),
            );
            if chosen && opening {
                response.request_focus();
            }
        }
    });
}

/// The right column: the category's name and line, and its cards.
pub(super) fn page(ui: &mut Ui, category: CardCategory, looks: &Looks, fill_colour: Color32) {
    ui.label(RichText::new(category_name(category)).heading());
    let index = CATEGORIES.iter().position(|&other| other == category);
    ui.label(small_muted(text(&CATEGORY_LINES[index.unwrap_or(0)])));
    ui.add_space(ITEM_SPACING_POINTS);
    row(
        ui,
        SMALL_POINTS + 4.0,
        |_| {},
        |cost, round| {
            cost.label(small_muted(text(&CARD_COST)));
            round.label(small_muted(text(&CARD_ROUND)));
        },
    );
    for card in cards_of(category) {
        divider(ui);
        card_row_of(ui, card, looks, fill_colour);
    }
}

/// A line `height` high: what `left` adds, and the cells of the two columns
/// at the right.
fn row(ui: &mut Ui, height: f32, left: impl FnOnce(&mut Ui), cells: impl FnOnce(&mut Ui, &mut Ui)) {
    let size = egui::vec2(ui.available_width(), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut rect = rect;
    // The scroll bar floats over the right edge.
    rect.max.x -= ITEM_SPACING_POINTS;
    let (rest, round) = rect.split_left_right_at_x(rect.right() - ROUND_POINTS);
    let (name, cost) = rest.split_left_right_at_x(rest.right() - COST_POINTS);
    let mut part = |rect: egui::Rect, salt: &str, layout: Layout| {
        let builder = UiBuilder::new().id_salt(salt).max_rect(rect).layout(layout);
        ui.new_child(builder)
    };
    let to_the_right = Layout::right_to_left(Align::Center);
    left(&mut part(
        name,
        "name",
        Layout::left_to_right(Align::Center),
    ));
    let mut cost = part(cost, "cost", to_the_right);
    let mut round = part(round, "round", to_the_right);
    cells(&mut cost, &mut round);
}

/// A card: the shape of the kind it names, its name, its cost and its first
/// round, and its text under them.
fn card_row_of(ui: &mut Ui, card: &CardRow, looks: &Looks, fill_colour: Color32) {
    let words = RichText::new(card_text(card.card)).text_style(TextStyle::Small);
    ui.push_id(card.identifier, |ui| {
        row(
            ui,
            BODY_POINTS + ITEM_SPACING_POINTS / 2.0,
            |ui| {
                let (place, _) =
                    ui.allocate_exact_size(Vec2::new(SHAPE_POINTS, BODY_POINTS), Sense::hover());
                if let Some(kind) = card.names {
                    let left = place.left_center() + egui::vec2(BODY_POINTS / 2.0, 0.0);
                    let shape = egui::Rect::from_center_size(left, Vec2::splat(BODY_POINTS));
                    paint_kind_icon(ui.painter(), shape, &(looks.kind)(kind), fill_colour);
                }
                ui.label(card_name(card.card));
                if let Some(kind) = variant_kind(card.card) {
                    ui.label(small_muted(kind_name(kind)));
                }
            },
            |cost, round| {
                cost.label(cost_of(card.card));
                round.label(card.first_round.to_string());
            },
        );
        let mut under_the_name = ui.available_rect_before_wrap();
        under_the_name.min.x += SHAPE_POINTS + ui.spacing().item_spacing.x;
        under_the_name.max.x -= COST_POINTS + ROUND_POINTS + ITEM_SPACING_POINTS;
        ui.scope_builder(UiBuilder::new().max_rect(under_the_name), |ui| {
            ui.add(Label::new(words).wrap());
        });
    });
}
