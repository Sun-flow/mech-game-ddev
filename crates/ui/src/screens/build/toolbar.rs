//! The top bar's items and the toolbar (SPECS.md section 10.5, "Contents",
//! and section 10.1, "Bars").

use egui::{Button, Label, Layout, Response, RichText, TextStyle, Ui};
use session::DraftEdit;
use settings::{Action, Bindings};

use super::{Build, Press, State, bound_key, hint_line, paint_tick, paint_warning, texts};
use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::pieces::{NUMBER, clock, fill, match_top_bar, thousands};
use crate::base::theme::{
    COLOURS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font,
};

/// The top bar (section 10.5): "Round n", the build timer, the player's
/// gold, "Packs k / 3" and the army value at the left; the banner and every
/// player's LP come from the shared bar.
pub(super) fn top_bar(context: &mut ScreenContext<'_, '_>, build: &Build<'_>) -> Response {
    let round = fill(&texts::ROUND, &[(NUMBER, &build.phase.round.to_string())]);
    let timer = build.phase.timer_left_ms.map(|ms| clock(u64::from(ms)));
    let gold = thousands(build.gold().into());
    let packs_most = sim::data::rule_constants().packs_per_round.to_string();
    let packs = fill(
        &texts::PACK_COUNT,
        &[
            (NUMBER, &build.plan().packs.len().to_string()),
            ("M", &packs_most),
        ],
    );
    let army = thousands(build.army_value().into());
    match_top_bar(context, move |ui| {
        ui.spacing_mut().item_spacing.x = ITEM_SPACING_POINTS;
        ui.label(round);
        if let Some(timer) = timer {
            labelled(ui, &texts::BUILD_TIME, timer);
        }
        labelled(ui, &texts::GOLD, gold);
        labelled(ui, &texts::PACKS, packs);
        labelled(ui, &texts::ARMY_VALUE, army);
    })
}

/// A value of the top bar with its name in small muted text before it.
fn labelled(ui: &mut Ui, name: &crate::base::text::TextEntry, value: String) {
    ui.add_space(ITEM_SPACING_POINTS * 2.0);
    ui.label(
        RichText::new(text(name))
            .text_style(TextStyle::Small)
            .color(colour(COLOURS.muted_text)),
    );
    ui.label(value);
}

/// A button's tooltip: its name and the key bound to its action.
pub(super) fn tooltip_text(
    name: &crate::base::text::TextEntry,
    bindings: &Bindings,
    action: Action,
) -> String {
    match bound_key(bindings, action) {
        Some(key) => fill(&texts::WITH_KEY, &[("ACTION", text(name)), ("KEY", &key)]),
        None => text(name).to_string(),
    }
}

/// Shows the toolbar in `ui`, its region: Undo, Grid, Rotate and Sell, the
/// hint line, and Lock in. Returns the button pressed, if one was.
pub(super) fn show(
    ui: &mut Ui,
    state: &State,
    build: &Build<'_>,
    bindings: &Bindings,
    now_ms: u64,
) -> Option<Press> {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0, colour(COLOURS.panel));
    let inner = rect.shrink2(egui::vec2(PANEL_MARGIN_POINTS / 2.0, 0.0));
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(egui::Align::Center)),
    );
    bar.set_clip_rect(inner.intersect(ui.clip_rect()));
    let ui = &mut bar;

    let planning = build.planning();
    let movable = build.movable(&state.selection);
    let rotatable = state.placing.is_some()
        || (!movable.is_empty()
            && build
                .check(&DraftEdit::Rotate {
                    packs: movable.clone(),
                })
                .is_ok());
    let sale = (!movable.is_empty()).then(|| build.check(&DraftEdit::Sell { packs: movable }));
    let sellable = matches!(sale, Some(Ok(())));
    let sale_refused = match sale {
        Some(Err(refusal)) => super::refusal_words(refusal),
        _ => None,
    };

    let mut pressed = None;
    let mut button = |ui: &mut Ui,
                      name: &crate::base::text::TextEntry,
                      action: Action,
                      enabled: bool,
                      selected: Option<bool>,
                      press: Press,
                      extra: Option<&str>| {
        let mut tip = tooltip_text(name, bindings, action);
        if let Some(extra) = extra {
            tip = format!("{tip}\n{extra}");
        }
        let mut widget = Button::new(text(name));
        if let Some(selected) = selected {
            widget = widget.selected(selected);
        }
        let response = ui.add_enabled(enabled, widget);
        if selected == Some(true) {
            // The grid is shown: a tick in the button's left padding.
            let mark = egui::Rect::from_center_size(
                egui::pos2(response.rect.left() + 7.0, response.rect.center().y),
                egui::Vec2::splat(9.0),
            );
            paint_tick(ui.painter(), mark, colour(COLOURS.text));
        }
        let response = focus::tooltip(response, &tip);
        if response.clicked() {
            pressed = Some(press);
        }
    };
    button(
        ui,
        &texts::UNDO,
        Action::BuildUndo,
        planning && build.phase.can_undo,
        None,
        Press::Undo,
        None,
    );
    button(
        ui,
        &texts::GRID,
        Action::BuildToggleGrid,
        planning,
        Some(state.grid),
        Press::Grid,
        None,
    );
    button(
        ui,
        &texts::ROTATE,
        Action::BuildRotate,
        planning && rotatable,
        None,
        Press::Rotate,
        None,
    );
    button(
        ui,
        &texts::SELL,
        Action::BuildSell,
        planning && sellable,
        None,
        Press::Sell,
        sale_refused.as_deref(),
    );

    let lock_words = text(&texts::LOCK_IN);
    let lock_width = ui
        .painter()
        .layout_no_wrap(
            lock_words.to_string(),
            font(&TextStyle::Button),
            colour(COLOURS.text),
        )
        .size()
        .x
        + ui.spacing().button_padding.x * 4.0;
    let hint_width = (ui.available_width() - lock_width - ITEM_SPACING_POINTS).max(0.0);
    let notice = state
        .notice
        .filter(|notice| now_ms.saturating_sub(notice.since_ms) < super::NOTICE_MS);
    let (words, words_colour) = match notice {
        Some(notice) => (text(&notice.words).to_string(), colour(COLOURS.warning)),
        None => (hint_line(bindings), colour(COLOURS.muted_text)),
    };
    ui.allocate_ui_with_layout(
        egui::vec2(hint_width, ui.available_height()),
        Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(hint_width);
            if notice.is_some() {
                let (mark, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(SMALL_POINTS), egui::Sense::hover());
                paint_warning(ui.painter(), mark);
            }
            ui.add(
                Label::new(
                    RichText::new(words)
                        .text_style(TextStyle::Small)
                        .color(words_colour),
                )
                .truncate(),
            );
        },
    );
    let lock = ui.add_enabled(
        planning,
        Button::new(RichText::new(lock_words).color(colour(COLOURS.text_on_accent)))
            .fill(colour(COLOURS.accent))
            .min_size(egui::vec2(lock_width, 0.0)),
    );
    let lock = focus::tooltip(
        lock,
        &tooltip_text(&texts::LOCK_IN, bindings, Action::BuildLockIn),
    );
    if lock.clicked() {
        pressed = Some(Press::LockIn);
    }
    pressed
}
