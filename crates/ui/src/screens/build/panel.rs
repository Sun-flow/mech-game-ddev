//! The selected-pack panel, shown while a pack is selected (SPECS.md
//! section 10.5, "Contents" and "The panel for other selections"; UI4,
//! UN15). It floats over the right edge of the arena and never changes the
//! arena view (Q146).

use egui::{
    Button, Frame, Grid, Label, RichText, Role, ScrollArea, Sense, TextStyle, Ui, WidgetInfo,
};
use session::DraftEdit;
use session::EditRefusal;
use sim::data::{pack, techs_for, unit_stats};
use sim::rules::tech_cost;
use sim::state::stats_with_techs;
use sim::{Fx, PackId, Slot, StatTotals, Tech, TechFault, UnitKind, UnitStats};

use super::{Build, FieldPack, State, pack_label, texts, unit_count};
use crate::base::context::text;
use crate::base::controls::paint_tick;
use crate::base::focus;
use crate::base::pieces::{
    Looks, NAME, NUMBER, attack_rate, divider, fill, kind_icon, kind_name, number, raw_sum,
    small_muted, team_colour, thousands,
};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS, colour,
};

/// Shows the panel in `ui`, its region, for the selection. Returns the tech
/// whose Buy was pressed, if one was, whether it can be bought or not: the
/// screen buys it or says why.
pub(super) fn show(
    ui: &mut Ui,
    state: &State,
    build: &Build<'_>,
    looks: &Looks,
) -> Option<(UnitKind, Tech)> {
    let rect = ui.max_rect();
    // The pointer over the panel is the panel's, not the field's under it:
    // a backdrop under the panel's own controls takes its clicks and drags
    // (Q146). It is no Tab stop.
    ui.interact(
        rect,
        ui.scope_id().with("backdrop"),
        Sense::CLICK | Sense::DRAG,
    );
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

/// The techs the owner of `pack` has for its kind, in purchase order.
fn techs_of(build: &Build<'_>, pack: &FieldPack) -> Vec<Tech> {
    player_techs(build, pack.owner, pack.kind)
}

/// The techs the player in `owner` has for `kind`, in purchase order: what
/// the match state holds, and for the local player the techs of the draft
/// plan too (Q139). The shop's stat block counts them as the panel does.
pub(super) fn player_techs(build: &Build<'_>, owner: Slot, kind: UnitKind) -> Vec<Tech> {
    let mut techs: Vec<Tech> = build
        .state()
        .player(owner)
        .map(|player| {
            player
                .techs
                .iter()
                .filter(|owned| owned.kind == kind)
                .map(|owned| owned.tech)
                .collect()
        })
        .unwrap_or_default();
    if owner == build.slot() {
        techs.extend(
            build
                .plan()
                .techs
                .iter()
                .filter(|planned| planned.kind == kind as u8)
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
        kind_icon(
            ui,
            looks,
            kind,
            team_colour(looks, build.view, selected.owner),
        );
        ui.label(RichText::new(kind_name(kind)).text_style(TextStyle::Heading));
        ui.label(small_muted(unit_count(kind)));
    });
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    let techs = techs_of(build, selected);
    stats(ui, "build_panel_stats", kind, &techs);
    divider(ui);
    statistics(ui, build, selected.id);
    if selected.owner != build.slot() {
        return None;
    }
    divider(ui);
    ui.label(fill(&texts::TECHS_FOR, &[(NAME, kind_name(kind))]));
    let mut bought = None;
    for &tech in techs_for(kind) {
        if tech_card(ui, build, kind, tech, techs.len()) {
            bought = Some((kind, tech));
        }
    }
    bought
}

/// A row of the stats: its name, how to read it from a kind's stats, how
/// to write it, and whether it is shown when the kind has none of it.
type StatRow = (
    &'static TextEntry,
    fn(&UnitStats) -> Fx,
    fn(Fx) -> String,
    bool,
);

/// The lines of the stats: name, effective value, and the base value
/// beside a changed one ("base 200"). Minimum range, splash and the barrier
/// only where the kind has them. Attacks per second has one decimal at
/// least, "1.0", and the other stats keep [`number`]'s form (section 10.1,
/// "Numbers"; Q294). The shop's stat block paints the same lines (section
/// 10.5), and the Units guide shows them (section 10.15).
pub(crate) fn stat_lines(
    kind: UnitKind,
    techs: &[Tech],
) -> Vec<(&'static str, String, Option<String>)> {
    let base = unit_stats(kind);
    let now = stats_with_techs(kind, techs);
    let rows: [StatRow; 10] = [
        (&texts::HP, |s| s.hp, number, true),
        (&texts::DAMAGE, |s| s.damage, number, true),
        (&texts::RANGE, |s| s.range, number, true),
        (&texts::MIN_RANGE, |s| s.min_range, number, false),
        (&texts::ATTACKS, |s| s.attacks_per_second, attack_rate, true),
        (&texts::MOVE_SPEED, |s| s.move_speed, number, true),
        (&texts::ARMOUR, |s| s.armour, number, true),
        (&texts::SPLASH, |s| s.splash_radius, number, false),
        (&texts::BARRIER_RADIUS, |s| s.barrier_radius, number, false),
        (&texts::BARRIER_HP, |s| s.barrier_hp, number, false),
    ];
    rows.into_iter()
        .filter_map(|(name, value_of, write, always)| {
            let (before, after) = (value_of(base), value_of(&now));
            if !always && before == Fx::ZERO && after == Fx::ZERO {
                return None;
            }
            let changed =
                (before != after).then(|| fill(&texts::BASE, &[(NUMBER, &write(before))]));
            Some((text(name), write(after), changed))
        })
        .collect()
}

/// The stats as a grid of three columns: name, value, and the base value
/// beside a changed one.
pub(crate) fn stats(ui: &mut Ui, id_salt: &str, kind: UnitKind, techs: &[Tech]) {
    Grid::new(id_salt)
        .num_columns(3)
        .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, 2.0))
        .show(ui, |ui| {
            for (name, value, base) in stat_lines(kind, techs) {
                ui.label(small_muted(name));
                ui.label(value);
                match base {
                    Some(base) => ui.label(small_muted(base)),
                    None => ui.label(""),
                };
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
            ui.label(small_muted(text(&texts::LAST_ROUND)));
            ui.label(small_muted(text(&texts::WHOLE_MATCH)));
            ui.end_row();
            // Damage is a raw `Fx` sum (R6.16), shown in whole points
            // rounded down as on the Result and Game over screens.
            let rows: [(&TextEntry, String, String); 3] = [
                (
                    &texts::DAMAGE_DEALT,
                    raw_sum(last.damage_dealt),
                    raw_sum(whole.damage_dealt),
                ),
                (
                    &texts::DAMAGE_SOAKED,
                    raw_sum(last.damage_soaked),
                    raw_sum(whole.damage_soaked),
                ),
                (
                    &texts::KILLS,
                    thousands(last.kills.into()),
                    thousands(whole.kills.into()),
                ),
            ];
            for (name, last, whole) in rows {
                ui.label(small_muted(text(name)));
                ui.label(last);
                ui.label(whole);
                ui.end_row();
            }
        });
}

/// One tech card: name, effect, and "Owned", or the cost with Buy. A card
/// whose tech the player cannot afford is faded, as a disabled control is,
/// and shows no reason; its Buy still takes a click, so the screen can say
/// why (section 10.5; Q129). Returns whether Buy was pressed.
fn tech_card(ui: &mut Ui, build: &Build<'_>, kind: UnitKind, tech: Tech, owned: usize) -> bool {
    let check = build.check(&DraftEdit::BuyTech { kind, tech });
    let cost = tech_cost(u32::try_from(owned).unwrap_or(u32::MAX));
    let owned_already = matches!(check, Err(EditRefusal::Tech(TechFault::AlreadyOwned)));
    let faded = build.planning() && !owned_already && check.is_err();
    let mut pressed = false;
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    ui.scope(|ui| {
        if faded && ui.is_enabled() {
            // Exactly once: a Ui egui has disabled is faded already.
            ui.multiply_opacity(ui.visuals().disabled_alpha());
        }
        Frame::new()
            .fill(colour(COLOURS.raised))
            .corner_radius(CORNER_RADIUS_POINTS)
            .inner_margin(ITEM_SPACING_POINTS)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(texts::tech_name(tech));
                ui.add(Label::new(small_muted(texts::tech_effect(tech))).wrap());
                if owned_already {
                    ui.horizontal(|ui| {
                        let success = colour(COLOURS.success);
                        let (mark, _) = ui.allocate_exact_size(
                            egui::Vec2::splat(SMALL_POINTS),
                            egui::Sense::hover(),
                        );
                        paint_tick(ui.painter(), mark, success);
                        ui.label(RichText::new(text(&texts::OWNED)).color(success));
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(fill(&texts::COST, &[(NUMBER, &thousands(cost.into()))]));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Locked in, Buy is disabled as every control
                            // that changes the plan is (section 10.5).
                            let response =
                                ui.add_enabled(build.planning(), Button::new(text(&texts::BUY)));
                            if faded {
                                response.widget_info(|| {
                                    WidgetInfo::labeled(Role::Button, false, text(&texts::BUY))
                                });
                            }
                            focus::scroll_into_view(&response);
                            pressed = response.clicked();
                        });
                    });
                }
            });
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
                ui.label(small_muted(fill(&texts::COST, &[(NUMBER, &cost)])));
            });
        });
    }
}
