//! The selected-pack panel, docked at the right while a pack is selected
//! (SPECS.md section 10.5, "Contents" and "The panel for other
//! selections"; UI4, UN15).

use egui::{Button, Color32, Frame, Grid, Label, RichText, ScrollArea, TextStyle, Ui};
use session::DraftEdit;
use session::EditRefusal;
use sim::data::{pack, techs_for, unit_stats};
use sim::rules::tech_cost;
use sim::state::stats_with_techs;
use sim::{Fx, PackId, Slot, StatTotals, Tech, TechFault, UnitKind, UnitStats};

use super::{
    Build, FieldPack, State, number, pack_label, paint_tick, refusal_words, texts, unit_count,
};
use crate::base::context::text;
use crate::base::focus;
use crate::base::pieces::{Looks, NAME, NUMBER, fill, kind_icon, thousands};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CORNER_RADIUS_POINTS, DIVIDER, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS,
    colour,
};

/// Shows the panel in `ui`, its region, for the selection. Returns the tech
/// whose Buy was pressed, if one was.
pub(super) fn show(
    ui: &mut Ui,
    state: &State,
    build: &Build<'_>,
    looks: &Looks,
) -> Option<(UnitKind, Tech)> {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0, colour(COLOURS.panel));
    let inner = rect.shrink(PANEL_MARGIN_POINTS / 2.0);
    let mut inner_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    inner_ui.set_clip_rect(inner.intersect(ui.clip_rect()));
    let selected: Vec<&FieldPack> = state
        .selection
        .iter()
        .filter_map(|&id| build.pack(id))
        .collect();
    let mut bought = None;
    ScrollArea::vertical()
        .id_salt("build_panel_scroll")
        .auto_shrink([false, false])
        .show(&mut inner_ui, |ui| match selected.as_slice() {
            [] => {}
            [one] => bought = one_pack(ui, build, looks, one),
            several => several_packs(ui, several),
        });
    bought
}

/// The team colour of the player in `slot`, which a kind's icon is filled
/// with.
fn team_colour(build: &Build<'_>, looks: &Looks, slot: Slot) -> Color32 {
    build
        .view
        .players
        .iter()
        .find(|player| player.slot == slot)
        .and_then(|player| (looks.team)(player.colour))
        .map_or(colour(COLOURS.text), |row| colour(row.colour))
}

/// Small muted text.
fn muted(words: impl Into<String>) -> RichText {
    RichText::new(words)
        .text_style(TextStyle::Small)
        .color(colour(COLOURS.muted_text))
}

/// A thin line between parts of the panel.
fn divider(ui: &mut Ui) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0, colour(DIVIDER));
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
}

/// The techs the owner of `pack` has for its kind, in purchase order: what
/// the match state holds, and for the local player the techs of the draft
/// plan too.
fn techs_of(build: &Build<'_>, pack: &FieldPack) -> Vec<Tech> {
    let mut techs: Vec<Tech> = build
        .state()
        .player(pack.owner)
        .map(|player| {
            player
                .techs
                .iter()
                .filter(|owned| owned.kind == pack.kind)
                .map(|owned| owned.tech)
                .collect()
        })
        .unwrap_or_default();
    if pack.owner == build.slot() {
        techs.extend(
            build
                .plan()
                .techs
                .iter()
                .filter(|planned| planned.kind == pack.kind as u8)
                .filter_map(|planned| Tech::from_number(planned.tech)),
        );
    }
    techs
}

/// One selected pack: its kind, stats, statistics, and for an own pack the
/// tech cards.
fn one_pack(
    ui: &mut Ui,
    build: &Build<'_>,
    looks: &Looks,
    selected: &FieldPack,
) -> Option<(UnitKind, Tech)> {
    let kind = selected.kind;
    ui.horizontal(|ui| {
        kind_icon(ui, looks, kind, team_colour(build, looks, selected.owner));
        ui.label(RichText::new(texts::kind_name(kind)).text_style(TextStyle::Heading));
        ui.label(muted(unit_count(kind)));
    });
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    let techs = techs_of(build, selected);
    stats(ui, kind, &techs);
    divider(ui);
    statistics(ui, build, selected.id);
    if selected.owner != build.slot() {
        return None;
    }
    divider(ui);
    ui.label(fill(&texts::TECHS_FOR, &[(NAME, texts::kind_name(kind))]));
    let mut bought = None;
    for &tech in techs_for(kind) {
        if tech_card(ui, build, kind, tech, techs.len()) {
            bought = Some((kind, tech));
        }
    }
    bought
}

/// A row of the stats: its name, how to read it from a kind's stats, and
/// whether it is shown when the kind has none of it.
type StatRow = (&'static TextEntry, fn(&UnitStats) -> Fx, bool);

/// The rows of the stats: name, effective value, and the base value beside
/// a changed one. Minimum range, splash and the barrier only where the
/// kind has them.
fn stats(ui: &mut Ui, kind: UnitKind, techs: &[Tech]) {
    let base = unit_stats(kind);
    let now = stats_with_techs(kind, techs);
    let rows: [StatRow; 10] = [
        (&texts::HP, |s| s.hp, true),
        (&texts::DAMAGE, |s| s.damage, true),
        (&texts::RANGE, |s| s.range, true),
        (&texts::MIN_RANGE, |s| s.min_range, false),
        (&texts::ATTACKS, |s| s.attacks_per_second, true),
        (&texts::MOVE_SPEED, |s| s.move_speed, true),
        (&texts::ARMOUR, |s| s.armour, true),
        (&texts::SPLASH, |s| s.splash_radius, false),
        (&texts::BARRIER_RADIUS, |s| s.barrier_radius, false),
        (&texts::BARRIER_HP, |s| s.barrier_hp, false),
    ];
    Grid::new("build_panel_stats")
        .num_columns(3)
        .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, 2.0))
        .show(ui, |ui| {
            for (name, value_of, always) in rows {
                let (before, after) = (value_of(base), value_of(&now));
                if !always && before == Fx::ZERO && after == Fx::ZERO {
                    continue;
                }
                ui.label(muted(text(name)));
                ui.label(number(after));
                if before == after {
                    ui.label("");
                } else {
                    ui.label(muted(fill(&texts::BASE, &[(NUMBER, &number(before))])));
                }
                ui.end_row();
            }
        });
}

/// The pack's damage dealt, damage soaked and kills, last round and whole
/// match (UN15).
fn statistics(ui: &mut Ui, build: &Build<'_>, id: PackId) {
    let totals = build
        .state()
        .pack_totals
        .iter()
        .find(|totals| totals.pack == id);
    let last = totals.map_or_else(StatTotals::default, |totals| totals.last_round);
    let whole = totals.map_or_else(StatTotals::default, |totals| totals.whole_match);
    ui.label(text(&texts::STATISTICS));
    Grid::new("build_panel_statistics")
        .num_columns(3)
        .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, 2.0))
        .show(ui, |ui| {
            ui.label("");
            ui.label(muted(text(&texts::LAST_ROUND)));
            ui.label(muted(text(&texts::WHOLE_MATCH)));
            ui.end_row();
            let rows: [(&TextEntry, i64, i64); 3] = [
                (&texts::DAMAGE_DEALT, last.damage_dealt, whole.damage_dealt),
                (
                    &texts::DAMAGE_SOAKED,
                    last.damage_soaked,
                    whole.damage_soaked,
                ),
                (&texts::KILLS, last.kills.into(), whole.kills.into()),
            ];
            for (name, last, whole) in rows {
                ui.label(muted(text(name)));
                ui.label(thousands(last));
                ui.label(thousands(whole));
                ui.end_row();
            }
        });
}

/// One tech card: name, effect, and "Owned", or the cost with Buy, or the
/// reason it cannot be bought. Returns whether Buy was pressed.
fn tech_card(ui: &mut Ui, build: &Build<'_>, kind: UnitKind, tech: Tech, owned: usize) -> bool {
    let check = build.check(&DraftEdit::BuyTech { kind, tech });
    let cost = tech_cost(u32::try_from(owned).unwrap_or(u32::MAX));
    let mut pressed = false;
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    Frame::new()
        .fill(colour(COLOURS.raised))
        .corner_radius(CORNER_RADIUS_POINTS)
        .inner_margin(ITEM_SPACING_POINTS)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(texts::tech_name(tech));
            ui.add(Label::new(muted(texts::tech_effect(tech))).wrap());
            match check {
                Err(EditRefusal::Tech(TechFault::AlreadyOwned)) => {
                    ui.horizontal(|ui| {
                        let success = colour(COLOURS.success);
                        let (mark, _) = ui.allocate_exact_size(
                            egui::Vec2::splat(SMALL_POINTS),
                            egui::Sense::hover(),
                        );
                        paint_tick(ui.painter(), mark, success);
                        ui.label(RichText::new(text(&texts::OWNED)).color(success));
                    });
                }
                Err(refusal) if build.planning() && refusal_words(refusal).is_some() => {
                    ui.label(muted(refusal_words(refusal).unwrap_or_default()));
                }
                _ => {
                    ui.horizontal(|ui| {
                        ui.label(fill(&texts::COST, &[(NUMBER, &thousands(cost.into()))]));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let response = ui.add_enabled(
                                build.planning() && check.is_ok(),
                                Button::new(text(&texts::BUY)),
                            );
                            focus::scroll_into_view(&response);
                            pressed = response.clicked();
                        });
                    });
                }
            }
        });
    pressed
}

/// Several packs selected: their number, their summed cost and one line per
/// pack, with no tech cards.
fn several_packs(ui: &mut Ui, packs: &[&FieldPack]) {
    ui.label(
        RichText::new(fill(
            &texts::SELECTED_COUNT,
            &[(NUMBER, &packs.len().to_string())],
        ))
        .text_style(TextStyle::Heading),
    );
    let total: u32 = packs
        .iter()
        .map(|selected| pack(selected.kind).cost)
        .fold(0, u32::saturating_add);
    ui.label(fill(
        &texts::SELECTED_COST,
        &[(NUMBER, &thousands(total.into()))],
    ));
    divider(ui);
    for selected in packs {
        ui.horizontal(|ui| {
            ui.label(pack_label(selected.kind, selected.round));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cost = thousands(pack(selected.kind).cost.into());
                ui.label(muted(fill(&texts::COST, &[(NUMBER, &cost)])));
            });
        });
    }
}
