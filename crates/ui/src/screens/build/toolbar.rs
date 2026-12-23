//! The top bar's items and the toolbar (SPECS.md section 10.5, "Contents",
//! and section 10.1, "Bars").

use egui::{Button, Label, Layout, Response, RichText, Role, TextStyle, Ui, WidgetInfo};
use session::view::own_pair;
use session::{DraftEdit, EditRefusal};
use settings::{Action, Bindings};
use sim::Slot;

use super::{Build, Press, State, hint_line, key_or_unbound, paint_warning, texts};
use crate::base::context::{ScreenContext, text};
use crate::base::controls::paint_tick;
use crate::base::focus;
use crate::base::pieces::{
    HeldStyle, NAME, NUMBER, SWATCH_POINTS, TopBar, fill, held_icon_of, held_icon_width,
    match_entry, match_name, match_top_bar_with, phase_timer, small_muted, team_swatch, text_width,
    thousands,
};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, SMALL_POINTS, colour, font,
};

/// The square the Grid button's tick is drawn in, in points: the tick
/// leaves 2 points of it free on each side.
const TICK_POINTS: f32 = 12.0;

/// The top bar (section 10.5): "Round n", the build timer with its warning
/// for the last 15 seconds (section 10.1, "Times"; Q300), the player's
/// gold, "Packs k / 3", the army value and, of the round's sells and moves,
/// those left (section 20.10) at the left; the banner and every
/// player's LP come from the shared bar.
///
/// Then the button "Beacon", for a player with one to draw, pressed while
/// it is drawn (section 20.10). Returns the bar and whether the button was
/// pressed.
pub(super) fn top_bar(
    context: &mut ScreenContext<'_, '_>,
    build: &Build<'_>,
    drawing: bool,
) -> (Response, bool) {
    let beacon = super::beacon::has_one(build);
    let mut beacon_pressed = false;
    let pressed = &mut beacon_pressed;
    let round = fill(&texts::ROUND, &[(NUMBER, &build.phase.round.to_string())]);
    let timer = build.phase.timer_left_ms.map(u64::from);
    let gold = thousands(build.gold().into());
    let packs_most = build.packs_most().to_string();
    let packs = fill(
        &texts::PACK_COUNT,
        &[
            (NUMBER, &build.plan().packs.len().to_string()),
            ("M", &packs_most),
        ],
    );
    let army = thousands(build.army_value().into());
    let sells = build.sells_shown();
    let moves = build.moves_shown();
    let board = board_line(build);
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    let left_width = {
        let ui = &*context.ui;
        let small = |words: &TextEntry| text_width(ui, text(words), font(&TextStyle::Small));
        let body = |words: &str| text_width(ui, words, font(&TextStyle::Body));
        let mut counted = vec![
            (&texts::GOLD, gold.as_str()),
            (&texts::PACKS, packs.as_str()),
            (&texts::ARMY_VALUE, army.as_str()),
            (&texts::SELL, sells.as_str()),
        ];
        counted.extend(timer.map(|_| (&texts::BUILD_TIME, "0:00")));
        counted.extend(moves.as_deref().map(|moves| (&texts::MOVE, moves)));
        let counted: f32 = counted
            .into_iter()
            .map(|(name, value)| small(name) + body(value) + ITEM_SPACING_POINTS * 4.0)
            .sum();
        let button = if beacon {
            super::beacon::button_width(ui)
        } else {
            0.0
        };
        let board = board.as_ref().map_or(0.0, |board| {
            let opponent = board.opponent.as_ref().map_or(0.0, |(slot, name)| {
                let icon = held_icon_width(build.view, *slot);
                SWATCH_POINTS + body(name) + icon + ITEM_SPACING_POINTS * 3.0
            });
            ITEM_SPACING_POINTS * 5.0 + body(&board.words) + opponent
        });
        body(&round) + counted + button + board
    };
    let extras = TopBar {
        units_icon: true,
        own_cards: build.after.as_ref().map(|player| player.cards.as_slice()),
        left_width,
    };
    let view = build.view;
    let (bar, units) = match_top_bar_with(context, extras, move |ui, roomy| {
        ui.spacing_mut().item_spacing.x = ITEM_SPACING_POINTS;
        ui.label(round);
        // Against the AI the build phase has no timer (section 4.3), and so
        // no warning (section 10.1, "Times"; Q300).
        if let Some(ms) = timer {
            ui.add_space(ITEM_SPACING_POINTS * 2.0);
            ui.label(small_muted(text(&texts::BUILD_TIME)));
            phase_timer(ui, ms, |time| time);
        }
        labelled(ui, &texts::GOLD, gold);
        let packs_at = labelled(ui, &texts::PACKS, packs);
        // Section 10.17: the tutorial's third step points here, and at
        // the shop's Chaff.
        crate::base::pieces::coach::mark(ui, crate::base::pieces::coach::Target::Chaff, packs_at);
        labelled(ui, &texts::ARMY_VALUE, army);
        // "Then the counts of sells and moves are left out, as the Sell
        // button shows its own" (section 20.10).
        if roomy {
            labelled(ui, &texts::SELL, sells);
            if let Some(moves) = moves {
                labelled(ui, &texts::MOVE, moves);
            }
        }
        if beacon {
            *pressed = super::beacon::button(ui, drawing, build.planning());
        }
        if let Some(board) = board {
            ui.add_space(ITEM_SPACING_POINTS * 4.0);
            ui.label(board.words);
            if let Some((slot, name)) = board.opponent {
                let _ = team_swatch(ui, &looks, match_entry(view, slot), weight);
                ui.label(name);
                let style = HeldStyle {
                    looks: &looks,
                    weight,
                };
                held_icon_of(ui, style, view, slot);
            }
        }
    });
    // Section 10.15 (Q233): the Units icon at the bar's right end.
    if units {
        context.open(crate::Screen::Units);
    }
    (bar, beacon_pressed)
}

/// Section 16.8: what a round robin's top bar adds on the Build screen.
struct BoardLine {
    /// "Board b against", or "Board b against a copy of NAME".
    words: String,
    /// The opponent's slot and name, after the words; none for a copy.
    opponent: Option<(Slot, String)>,
}

/// Section 16.8: "Board b against NAME" with the opponent's swatch, or
/// "Board b against a copy of NAME", for a round robin's player with a
/// board this round; `None` otherwise.
fn board_line(build: &Build<'_>) -> Option<BoardLine> {
    let local = build.view.local_slot;
    let pair = own_pair(build.view.pairs(), local)?;
    let (other, copy) = pair.opponent_of(local);
    let number = pair.board.to_string();
    let name = match_name(build.view, other);
    Some(if copy {
        BoardLine {
            words: fill(
                &texts::BOARD_AGAINST_COPY,
                &[(NUMBER, &number), (NAME, &name)],
            ),
            opponent: None,
        }
    } else {
        BoardLine {
            words: fill(&texts::BOARD_AGAINST, &[(NUMBER, &number)]),
            opponent: Some((other, name)),
        }
    })
}

/// A value of the top bar with its name in small muted text before it.
/// Returns where the two stand.
fn labelled(ui: &mut Ui, name: &TextEntry, value: String) -> egui::Rect {
    ui.add_space(ITEM_SPACING_POINTS * 2.0);
    let name = ui.label(small_muted(text(name)));
    name.rect.union(ui.label(value).rect)
}

/// A button's tooltip: its name and the key bound to its action, or
/// "unbound" where it has none (section 10.5; Q125).
pub(super) fn tooltip_text(name: &TextEntry, bindings: &Bindings, action: Action) -> String {
    let key = key_or_unbound(bindings, action);
    fill(&texts::WITH_KEY, &[("ACTION", text(name)), ("KEY", &key)])
}

/// Shows the toolbar in `ui`, its region: Undo, Grid, Rotate and Refund, the
/// hint line, and Lock in. Returns the button pressed, if one was. After
/// Lock in, Undo, Rotate and Refund are faded as disabled controls are, keep
/// their stops and still report a press, so the screen can say "Locked
/// in"; Grid works as before, and Lock in reads "Locked in" and is disabled
/// (section 10.5, "Locked in"; A192).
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
    // With too few moves left for the earlier packs selected the press says so.
    let rotatable = !movable.is_empty()
        && matches!(
            build.check(&DraftEdit::Rotate { packs: movable }),
            Ok(()) | Err(EditRefusal::NoMoveLeft)
        );
    // A refund of own packs of this round is refused only when a free copy it
    // brings has no room (R8.25, R20.17): the press then says so.
    let packs = build.refundable(&state.selection);
    let refundable = !packs.is_empty()
        && matches!(
            build.check(&DraftEdit::Refund { packs }),
            Ok(()) | Err(EditRefusal::NoRoom)
        );

    let mut pressed = None;
    let mut button = |ui: &mut Ui,
                      name: &crate::base::text::TextEntry,
                      action: Action,
                      enabled: bool,
                      selected: Option<bool>,
                      press: Press| {
        let tip = tooltip_text(name, bindings, action);
        let mut widget = Button::new(text(name));
        if let Some(selected) = selected {
            widget = widget.selected(selected);
        }
        // One scope in both states, so the button keeps its id, and with it
        // the keyboard focus, when the plan is locked in.
        let locked = !(planning || press == Press::Grid);
        let response = ui
            .scope(|ui| {
                if locked {
                    locked_button(ui, widget, text(name))
                } else {
                    ui.add_enabled(enabled, widget)
                }
            })
            .inner;
        if selected == Some(true) {
            // The grid is shown: the tick of section 10.1 (Q294) in the
            // button's left padding, its ink 8 points wide.
            let mark = egui::Rect::from_center_size(
                egui::pos2(response.rect.left() + 7.0, response.rect.center().y),
                egui::Vec2::splat(TICK_POINTS),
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
    );
    button(
        ui,
        &texts::GRID,
        Action::BuildToggleGrid,
        true,
        Some(state.grid),
        Press::Grid,
    );
    button(
        ui,
        &texts::ROTATE,
        Action::BuildRotate,
        planning && rotatable,
        None,
        Press::Rotate,
    );
    button(
        ui,
        &texts::REFUND,
        Action::BuildRefund,
        planning && refundable,
        None,
        Press::Refund,
    );

    // Lock in reads "Locked in" once the plan is locked in; it is as wide
    // as the longer of its two texts needs, so nothing in the toolbar moves
    // when it changes.
    let lock_words = text(if planning {
        &texts::LOCK_IN
    } else {
        &texts::LOCKED_IN
    });
    let lock_width = [&texts::LOCK_IN, &texts::LOCKED_IN]
        .into_iter()
        .map(|words| text_width(ui, text(words), font(&TextStyle::Button)))
        .fold(0.0, f32::max)
        + ui.spacing().button_padding.x * 4.0;
    let hint_width = (ui.available_width() - lock_width - ITEM_SPACING_POINTS).max(0.0);
    let notice = state
        .notice
        .as_ref()
        .filter(|notice| now_ms.saturating_sub(notice.since_ms) < super::NOTICE_MS);
    let (words, words_colour) = match notice {
        Some(notice) => (notice.words.clone(), colour(COLOURS.warning)),
        None if state.selling.on => (super::sell::hint(bindings), colour(COLOURS.muted_text)),
        None => {
            let words = state.beacon.as_ref().map_or_else(
                || hint_line(bindings),
                |drawing| super::beacon::hint(drawing).to_string(),
            );
            (words, colour(COLOURS.muted_text))
        }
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
    // Section 10.17: the tutorial's sixth step points here.
    crate::base::pieces::coach::mark(ui, crate::base::pieces::coach::Target::LockIn, lock.rect);
    // Locked in, the button's key does nothing, so its tooltip names none.
    let lock = if planning {
        focus::tooltip(
            lock,
            &tooltip_text(&texts::LOCK_IN, bindings, Action::BuildLockIn),
        )
    } else {
        lock
    };
    if lock.clicked() {
        pressed = Some(Press::LockIn);
    }
    pressed
}

/// A toolbar button that edits, once the plan is locked in, in a scope of its
/// caller's: drawn whole at
/// the opacity of a disabled control, with no hover or press look of its
/// own (section 10.1, "Disabled controls"), and named as one that cannot be
/// used; it keeps its place and its stop and still senses a click, which
/// egui's own disabled state would not.
pub(super) fn locked_button(ui: &mut Ui, widget: Button<'_>, name: &str) -> Response {
    ui.multiply_opacity(ui.visuals().disabled_alpha());
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.hovered = widgets.inactive;
    widgets.active = widgets.inactive;
    let response = ui.add(widget);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, false, name));
    response
}
