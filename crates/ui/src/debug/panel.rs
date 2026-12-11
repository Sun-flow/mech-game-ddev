//! The debug panel (SPECS.md section 13.7, `debug.panel`): a small window
//! with a check box for each debug view. What is checked goes out in
//! `UiOutput::debug_views`.
//!
//! Owned by package 31, which fills in this file and chooses the fields of
//! [`State`].
//!
//! The views are the distance field of a chosen team (as shaded cells), the
//! uniform grid, unit IDs, targets and hit discs; `render` draws them, the
//! unit IDs as the full number of each ID (Q211). The panel is a debug
//! screen: English only, not in the text table, outside the accessibility
//! checks, and worked by keyboard like any other (section 13.7). In an
//! online match only the overlay, the fault injection and the verification
//! texts work, so there its check boxes are disabled and no view is drawn.

use egui::{Align2, Id, RichText};
use session::view::{Place, PlayMode, View};
use sim::TeamId;

use crate::base::context::ScreenContext;
use crate::base::theme::{COLOURS, PANEL_MARGIN_POINTS, colour};
use crate::debug::DebugViewChoices;

#[cfg(test)]
mod tests;

/// The window's title.
const TITLE: &str = "Debug views";

/// What it keeps from one frame to the next: the check boxes, and which
/// team's distance field is chosen.
#[derive(Debug, Default)]
pub struct State {
    distance_field: bool,
    /// The team whose distance field is shown: 0 to 7, as the logs number
    /// teams.
    team: u8,
    uniform_grid: bool,
    unit_ids: bool,
    targets: bool,
    hit_discs: bool,
}

impl State {
    /// The views the check boxes ask for.
    fn choices(&self) -> DebugViewChoices {
        DebugViewChoices {
            distance_field: self.distance_field.then_some(TeamId(self.team)),
            uniform_grid: self.uniform_grid,
            unit_ids: self.unit_ids,
            targets: self.targets,
            hit_discs: self.hit_discs,
        }
    }
}

/// Shows it for one frame, when it is open.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let online = is_online(view);
    let teams = team_count(view);
    state.team = state.team.min(teams.saturating_sub(1));
    egui::Window::new(TITLE)
        .id(Id::unique("debug_panel"))
        .anchor(
            Align2::RIGHT_TOP,
            egui::vec2(-PANEL_MARGIN_POINTS, PANEL_MARGIN_POINTS * 4.0),
        )
        .resizable(false)
        .collapsible(false)
        .show(context.egui, |ui| {
            if online {
                ui.label(
                    RichText::new("The debug views do not work in an online match.")
                        .color(colour(COLOURS.muted_text)),
                );
            }
            ui.add_enabled_ui(!online, |ui| {
                ui.checkbox(&mut state.distance_field, "Distance field");
                ui.horizontal(|ui| {
                    ui.label("Team:");
                    for team in 0..teams {
                        ui.radio_value(&mut state.team, team, format!("Team {team}"));
                    }
                });
                ui.checkbox(&mut state.uniform_grid, "Uniform grid");
                ui.checkbox(&mut state.unit_ids, "Unit IDs");
                ui.checkbox(&mut state.targets, "Targets");
                ui.checkbox(&mut state.hit_discs, "Hit discs");
            });
        });
    context.out.debug_views = if online {
        DebugViewChoices::default()
    } else {
        state.choices()
    };
}

/// Whether the view is of an online lobby or match.
fn is_online(view: &View<'_>) -> bool {
    match &view.place {
        Place::Menu => false,
        Place::Lobby(lobby) => lobby.mode == PlayMode::Online,
        Place::Match(in_match) => in_match.mode == PlayMode::Online,
    }
}

/// How many teams there are to choose from: those of the match, or two.
fn team_count(view: &View<'_>) -> u8 {
    let teams = match &view.place {
        Place::Match(in_match) => in_match
            .state
            .players
            .iter()
            .map(|player| player.team.0.saturating_add(1))
            .max()
            .unwrap_or(2),
        Place::Menu | Place::Lobby(_) => 2,
    };
    teams.clamp(1, 8)
}
