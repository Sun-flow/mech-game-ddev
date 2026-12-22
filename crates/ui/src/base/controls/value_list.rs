//! The value stepper that also opens a list of all its values (SPECS.md
//! section 10.3, "Match settings", and 20.10; A224, P71.16): for a setting
//! with three or more values that are not steps of one quantity.

use egui::accesskit::Role;
use egui::{
    Align2, Area, EventFilter, Id, Key, Modifiers, Order, Rect, Response, Sense, Stroke, TextStyle,
    Ui, WidgetInfo,
};

use super::{Press, Step, paint_tick, value_bar};
use crate::base::focus;
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, colour, font, paint_control_box,
};

/// The height of a value of the list, the margin around them all, and the
/// space between the bar and the list, in points (the mockup).
const ITEM_HEIGHT: f32 = 34.0;
const MARGIN: f32 = 4.0;
const GAP: f32 = 4.0;
/// Where the tick and the words of a value stand from its left.
const TICK_CENTRE: f32 = 18.0;
const TICK_SIDE: f32 = 16.0;
const WORDS_LEFT: f32 = 38.0;

/// One value of a list.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Choice<'a> {
    /// The value's words.
    pub(crate) words: &'a str,
    /// Whether it can be chosen now.
    pub(crate) enabled: bool,
}

/// A list that is open: which control it belongs to and the value marked to
/// be chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct OpenList {
    owner: Id,
    marked: usize,
    /// The value the control had when it was marked.
    current: usize,
}

/// What the player asked of the control.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Asked {
    /// A value one step on, as from a stepper.
    Step(Step),
    /// The value with this index.
    Value(usize),
}

/// The value after `from`, one step on, that can be chosen, going round;
/// `from` when there is no other.
fn next_enabled(choices: &[Choice<'_>], from: usize, step: Step) -> usize {
    let mut index = from;
    for _ in 1..choices.len() {
        index = super::step_choice(index, choices.len(), step);
        if choices.get(index).is_some_and(|choice| choice.enabled) {
            return index;
        }
    }
    from
}

/// A value control as [`super::stepper`]'s, whose value, clicked, and whose
/// Space and Enter open a list of `choices` under it, `current` being the
/// one it has. `open` says which control's list is open, one at most; the
/// bar keeps the focus while its list is open.
pub(crate) fn stepper_with_list(
    ui: &mut Ui,
    (label, labelled_by): (&str, Id),
    (choices, current): (&[Choice<'_>], usize),
    enabled: bool,
    width: f32,
    open: &mut Option<OpenList>,
) -> Option<Asked> {
    let owner = labelled_by.with("value_list");
    let mut marked = open
        .filter(|list| list.owner == owner && enabled)
        .map(|list| {
            // A value changed while the list is open, as by Left and Right,
            // is marked (P71.16).
            let marked = if list.current == current {
                list.marked
            } else {
                current
            };
            marked.min(choices.len().saturating_sub(1))
        });
    // While the list is open the bar says the value marked in it.
    let words = |index: usize| choices.get(index).map_or("", |choice| choice.words);
    let value = words(current);
    let (bar, press) = value_bar(ui, label, Some(labelled_by), value, enabled, width);
    if let Some(index) = marked {
        ui.ctx().accesskit_node_builder(bar.id, |node| {
            node.set_value(words(index).to_string());
            node.set_expanded(true);
        });
    }
    let mut asked = None;
    match (press, marked) {
        (Some(Press::Back), _) => asked = Some(Asked::Step(Step::Back)),
        (Some(Press::Forward), _) => asked = Some(Asked::Step(Step::Forward)),
        (Some(Press::Middle), None) => {
            marked = Some(current);
            bar.request_focus();
        }
        // A second click on the bar closes the list; Space or Enter choose.
        (Some(Press::Middle), Some(index)) => {
            if bar.interact_pointer_pos().is_none() && index != current {
                asked = Some(Asked::Value(index));
            }
            marked = None;
        }
        (None, _) => {}
    }
    // A click on a part of the list that chooses nothing takes the focus from
    // the bar and gives it to nothing: the bar takes it back.
    if marked.is_some() && focus::focused(ui.ctx()).is_none() {
        bar.request_focus();
    }
    if let Some(index) = marked {
        marked = if bar.has_focus() {
            let index = keys(&bar, choices, index);
            let chosen = list(&bar, choices, current, index);
            if let Shown::Chosen(chosen) = chosen {
                asked = (chosen != current).then_some(Asked::Value(chosen));
            }
            chosen.marked()
        } else {
            None
        };
    }
    if marked.is_some() && focus::take_escape(ui.ctx()) {
        marked = None;
    }
    let was_open = open.is_some_and(|list| list.owner == owner);
    if let Some(marked) = marked {
        *open = Some(OpenList {
            owner,
            marked,
            current,
        });
    } else if was_open {
        *open = None;
    }
    asked
}

/// Up and Down move the mark while the bar has the focus, which Escape does
/// not take from it.
fn keys(bar: &Response, choices: &[Choice<'_>], marked: usize) -> usize {
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
        ..EventFilter::default()
    };
    bar.ctx
        .memory_mut(|memory| memory.set_focus_lock_filter(bar.id, filter));
    focus::hold_keys(&bar.ctx, &[Key::ArrowUp, Key::ArrowDown]);
    let take = |key| {
        bar.ctx
            .input_mut(|input| input.consume_key(Modifiers::NONE, key))
    };
    if take(Key::ArrowUp) {
        next_enabled(choices, marked, Step::Back)
    } else if take(Key::ArrowDown) {
        next_enabled(choices, marked, Step::Forward)
    } else {
        marked
    }
}

/// What a frame of the list came to.
#[derive(Clone, Copy)]
enum Shown {
    /// It stays open with this value marked.
    Open(usize),
    /// This value was clicked.
    Chosen(usize),
    /// A click outside closed it.
    Closed,
}

impl Shown {
    fn marked(self) -> Option<usize> {
        match self {
            Shown::Open(marked) => Some(marked),
            Shown::Chosen(_) | Shown::Closed => None,
        }
    }
}

/// Draws the list under `bar`, or over it where there is no room below.
fn list(bar: &Response, choices: &[Choice<'_>], current: usize, marked: usize) -> Shown {
    let ctx = &bar.ctx;
    let window = ctx.content_rect();
    let size = egui::vec2(
        bar.rect.width(),
        ITEM_HEIGHT * choices.len() as f32 + 2.0 * MARGIN,
    );
    let below = bar.rect.bottom() + GAP;
    let above = bar.rect.top() - GAP - size.y;
    let top = if below + size.y > window.bottom() && above >= window.top() {
        above
    } else {
        below
    };
    let rect = Rect::from_min_size(egui::pos2(bar.rect.left(), top), size);
    let mut shown = Shown::Open(marked);
    Area::new(bar.id.with("list"))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain_to(window)
        .show(ctx, |ui| {
            // The whole box takes the pointer, so nothing under it does.
            let (rect, _) = ui.allocate_exact_size(size, Sense::CLICK);
            let outline = Stroke::new(1.0, colour(CONTROL_OUTLINE));
            paint_control_box(ui.painter(), rect, colour(COLOURS.panel), outline);
            for (index, choice) in choices.iter().enumerate() {
                let at = Rect::from_min_size(
                    rect.min + egui::vec2(MARGIN, MARGIN + ITEM_HEIGHT * index as f32),
                    egui::vec2(size.x - 2.0 * MARGIN, ITEM_HEIGHT),
                );
                let item = ui.interact(at, bar.id.with(("value", index)), Sense::CLICK);
                item.widget_info(|| {
                    WidgetInfo::selected(
                        Role::ListBoxOption,
                        choice.enabled,
                        index == current,
                        choice.words,
                    )
                });
                let moved = ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
                if choice.enabled && item.hovered() && moved {
                    shown = Shown::Open(index);
                }
                if choice.enabled && item.clicked() {
                    shown = Shown::Chosen(index);
                }
                paint_choice(ui, at, choice, index == current, index == marked);
            }
        });
    let outside = ctx.input(|input| {
        let pressed = input.pointer.any_pressed();
        let at = input.pointer.interact_pos();
        pressed && at.is_some_and(|at| !rect.contains(at) && !bar.rect.contains(at))
    });
    if outside { Shown::Closed } else { shown }
}

/// One value of the list: a tick on the current one, the words, and the
/// background of the one marked.
fn paint_choice(ui: &Ui, at: Rect, choice: &Choice<'_>, current: bool, marked: bool) {
    let painter = ui.painter();
    if marked {
        painter.rect_filled(at, CORNER_RADIUS_POINTS, colour(COLOURS.raised));
    }
    if current {
        let centre = egui::pos2(at.left() + TICK_CENTRE, at.center().y);
        let tick = Rect::from_center_size(centre, egui::Vec2::splat(TICK_SIDE));
        paint_tick(painter, tick, colour(COLOURS.success));
    }
    let ink = if choice.enabled {
        COLOURS.text
    } else {
        COLOURS.muted_text
    };
    painter.text(
        egui::pos2(at.left() + WORDS_LEFT, at.center().y),
        Align2::LEFT_CENTER,
        choice.words,
        font(&TextStyle::Body),
        colour(ink),
    );
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;

    /// "Left and Right change the value while the list is open too, and it
    /// stays open with the new value marked" (P71.16): Enter then closes the
    /// list on that value.
    #[test]
    fn a224_a_step_marks_the_new_value() {
        #[derive(Default)]
        struct Setting {
            value: usize,
            open: Option<OpenList>,
            asked: Vec<Asked>,
        }
        let mut harness = Harness::new_ui_state(
            |ui, setting: &mut Setting| {
                let choices = ["Off", "Random", "Two bars"].map(|words| Choice {
                    words,
                    enabled: true,
                });
                let label = ui.label("Walls").id;
                let named = ("Walls", label);
                let values = (choices.as_slice(), setting.value);
                let open = &mut setting.open;
                let asked = stepper_with_list(ui, named, values, true, 300.0, open);
                match asked {
                    Some(Asked::Step(step)) => {
                        setting.value = next_enabled(&choices, setting.value, step);
                    }
                    Some(Asked::Value(index)) => setting.value = index,
                    None => {}
                }
                setting.asked.extend(asked);
            },
            Setting::default(),
        );
        harness.get_by_role(Role::SpinButton).focus();
        harness.run_ok();
        for key in [Key::Space, Key::ArrowRight, Key::Enter] {
            harness.key_press(key);
            harness.run_ok();
        }
        assert!(harness.state().open.is_none());
        assert_eq!(harness.state().asked, [Asked::Step(Step::Forward)]);
        assert_eq!(harness.state().value, 1);
    }
}
