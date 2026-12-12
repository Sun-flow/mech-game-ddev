//! The Sandbox (SPECS.md section 13.7): a debug screen reached from an
//! extra button on the main menu. It is in English only and has no part of
//! the text table. What its buttons ask goes out as
//! `AppRequest::Debug(DebugRequest::Sandbox(..))`.
//!
//! Owned by package 31, which fills in this file: the fields of [`State`]
//! and the body of [`show`].
//!
//! For each of the two sides: a count from 0 to 10 for each pack kind and a
//! check box for each tech of each kind. A seed field, a wall layout choice,
//! the buttons Run, Pause, Step, Reset and Back, and a speed choice of 1x,
//! 2x, 4x, 8x and 16x. The controls are docked at the left; once Run has
//! made a battle, `game` shows it through a view with `PlayMode::Sandbox`,
//! and the rest of the screen is the Battle screen's view of it. Back, or
//! Escape, drops the battle and returns to the main menu. Every control is
//! a stop for Tab and works by keyboard (section 13.7), though the screen
//! is outside the accessibility checks.

use egui::{Button, CollapsingHeader, DragValue, RichText, ScrollArea};
use session::view::{PhaseView, Place, PlayMode, View};
use sim::data::{layout, techs_for};
use sim::state::tech_mask;
use sim::{LayoutId, Tech, TechMask, UnitKind, WallLayoutId};

use crate::base::context::ScreenContext;
use crate::base::focus;
use crate::base::theme::{COLOURS, ITEM_SPACING_POINTS, colour};
use crate::debug::{DebugRequest, SandboxRequest, SandboxSetup, SandboxSide, SandboxSpeed};
use crate::frame::AppRequest;
use crate::screens::battle;

#[cfg(test)]
mod tests;

/// The width of the docked controls, in points.
const CONTROLS_WIDTH_POINTS: f32 = 360.0;

/// Section 13.7: "a count from 0 to 10 for each pack kind".
const MOST_PACKS: u8 = 10;

/// The seed field's text at first.
const FIRST_SEED: &str = "1";

/// The speed choice, in order.
const SPEEDS: [(SandboxSpeed, &str); 5] = [
    (SandboxSpeed::X1, "1x"),
    (SandboxSpeed::X2, "2x"),
    (SandboxSpeed::X4, "4x"),
    (SandboxSpeed::X8, "8x"),
    (SandboxSpeed::X16, "16x"),
];

/// What the screen keeps from one frame to the next: the two sides' counts
/// and techs, the seed, the wall layout and the speed.
#[derive(Debug)]
pub struct State {
    sides: [SandboxSide; 2],
    /// The seed field's text: a whole number when Run is possible.
    seed: String,
    /// The wall layout: 0 for none, or 1 to 5.
    wall_layout: u8,
    speed: SandboxSpeed,
    /// The Battle screen's own state, for the battle's view.
    battle: battle::State,
}

impl Default for State {
    fn default() -> State {
        let side = SandboxSide {
            packs: [0; UnitKind::COUNT],
            techs: [TechMask(0); UnitKind::COUNT],
        };
        State {
            sides: [side; 2],
            seed: FIRST_SEED.to_string(),
            wall_layout: 0,
            speed: SandboxSpeed::X1,
            battle: battle::State::default(),
        }
    }
}

/// Shows the screen for one frame.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let mut asked = Vec::new();
    let mut back = false;
    egui::Panel::left("sandbox_controls")
        .resizable(false)
        .exact_size(CONTROLS_WIDTH_POINTS)
        .show(context.ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                back = controls(ui, state, &mut asked);
            });
        });
    if shows_a_battle(context.input.view) {
        battle::show(context, &mut state.battle);
    } else {
        context.ui.vertical_centered(|ui| {
            ui.add_space(ITEM_SPACING_POINTS * 4.0);
            ui.label(
                RichText::new("Set up both sides and press Run.").color(colour(COLOURS.muted_text)),
            );
        });
    }
    // Escape goes back, as Back does (section 10.1).
    if focus::take_escape(context.egui) {
        back = true;
    }
    if back {
        asked.push(SandboxRequest::Back);
        context.close();
    }
    for request in asked {
        context
            .out
            .requests
            .push(AppRequest::Debug(DebugRequest::Sandbox(request)));
    }
}

/// The docked controls. Returns whether Back was pressed; the other
/// buttons' requests are pushed onto `asked`.
fn controls(ui: &mut egui::Ui, state: &mut State, asked: &mut Vec<SandboxRequest>) -> bool {
    let mut back = false;
    ui.heading("Sandbox");
    let seed = parse_seed(&state.seed);
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(seed.is_some(), Button::new("Run")).clicked()
            && let Some(seed) = seed
        {
            asked.push(SandboxRequest::Run(setup(state, seed)));
        }
        if ui.button("Pause").clicked() {
            asked.push(SandboxRequest::Pause);
        }
        if ui.button("Step").clicked() {
            asked.push(SandboxRequest::Step);
        }
        if ui.button("Reset").clicked() {
            asked.push(SandboxRequest::Reset);
        }
        back = ui.button("Back").clicked();
    });
    ui.horizontal(|ui| {
        ui.label("Speed:");
        for (speed, words) in SPEEDS {
            if ui.selectable_label(state.speed == speed, words).clicked() && state.speed != speed {
                state.speed = speed;
                asked.push(SandboxRequest::SetSpeed(speed));
            }
        }
    });
    ui.horizontal(|ui| {
        let label = ui.label("Seed:");
        ui.text_edit_singleline(&mut state.seed)
            .labelled_by(label.id);
    });
    if seed.is_none() {
        ui.label(
            RichText::new("The seed is a whole number from 0 to 18446744073709551615.")
                .color(colour(COLOURS.warning)),
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Walls:");
        ui.radio_value(&mut state.wall_layout, 0, "None");
        // The sandbox is a duel: only the duel's wall layouts (R16.1).
        for WallLayoutId(number) in layout(LayoutId::Duel).walls_allowed.iter().copied() {
            ui.radio_value(&mut state.wall_layout, number, format!("Layout {number}"));
        }
    });
    for (index, side) in state.sides.iter_mut().enumerate() {
        let shown = CollapsingHeader::new(format!("Side {index}"))
            .id_salt(("sandbox_side", index))
            .default_open(index == 0)
            .show(ui, |ui| side_controls(ui, index, side));
        focus::scroll_into_view(&shown.header_response);
    }
    back
}

/// One side: a count for each pack kind, in the order of section 12.1, and
/// under each kind a check box for each of its techs, in the order of
/// section 12.3.
fn side_controls(ui: &mut egui::Ui, index: usize, side: &mut SandboxSide) {
    for kind in UnitKind::ALL {
        let name = UnitKind::NAMES[kind as usize];
        ui.horizontal(|ui| {
            let label = ui.label(name);
            if let Some(count) = side.packs.get_mut(kind as usize) {
                let field = ui
                    .add(DragValue::new(count).range(0..=MOST_PACKS))
                    .labelled_by(label.id);
                focus::scroll_into_view(&field);
            }
        });
        let Some(mask) = side.techs.get_mut(kind as usize) else {
            continue;
        };
        let techs = CollapsingHeader::new(format!("{name} techs"))
            .id_salt(("sandbox_techs", index, kind as usize))
            .show(ui, |ui| {
                for &tech in techs_for(kind) {
                    let bit = tech_mask(&[tech]).0;
                    let mut checked = mask.0 & bit != 0;
                    let check_box = ui.checkbox(&mut checked, tech_name(tech));
                    focus::scroll_into_view(&check_box);
                    if check_box.changed() {
                        mask.0 = if checked { mask.0 | bit } else { mask.0 & !bit };
                    }
                }
            });
        focus::scroll_into_view(&techs.header_response);
    }
}

/// A tech's identifier from section 12.3, as the logs write it.
fn tech_name(tech: Tech) -> &'static str {
    Tech::IDENTIFIERS
        .get(usize::from(tech as u8).saturating_sub(1))
        .copied()
        .unwrap_or_default()
}

/// The seed field's number: a whole number from 0 to the largest `u64`,
/// with spaces around it allowed; `None` for anything else.
fn parse_seed(text: &str) -> Option<u64> {
    text.trim().parse().ok()
}

/// What Run is given: the two sides, each count at most 10, the seed and
/// the wall layout.
fn setup(state: &State, seed: u64) -> SandboxSetup {
    let mut sides = state.sides;
    for side in &mut sides {
        for count in &mut side.packs {
            *count = (*count).min(MOST_PACKS);
        }
    }
    SandboxSetup {
        sides,
        seed,
        wall_layout: WallLayoutId(state.wall_layout.min(WallLayoutId::MAX)),
    }
}

/// Whether the view is the sandbox's battle, which `game` builds once Run
/// has made one.
fn shows_a_battle(view: &View<'_>) -> bool {
    matches!(
        &view.place,
        Place::Match(in_match)
            if in_match.mode == PlayMode::Sandbox && matches!(in_match.phase, PhaseView::Battle(_))
    )
}
