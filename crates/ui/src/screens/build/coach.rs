//! The Build screen's part of the tutorial's coach (SPECS.md section
//! 10.17): where the areas of the field a step points at are on screen,
//! and the panel's place between the info box and the toolbar.

use camera::WorldPoint;
use egui::{Rect, Ui};
use sim::data::layout;
use sim::rules::pack_box;

use super::Build;
use super::field::Projection;
pub(super) use crate::base::pieces::coach::Deed;
use crate::base::pieces::coach::{self, Slot, Target};
use crate::base::pieces::world_units;
use crate::frame::UiOutput;

/// How far inside the arena view an area's highlight is kept, in points,
/// so that its outline shows where the area runs out of view.
const VIEW_INSET_POINTS: f32 = coach::HIGHLIGHT_GAP_POINTS + coach::HIGHLIGHT_WIDTH_POINTS;

/// Whether the tutorial deselects every pack in this frame.
pub(super) fn deselects(ctx: &egui::Context) -> bool {
    coach::deselects(ctx)
}

/// Tells the coach what the player did on the field, for the rows of a
/// step's checklist (section 10.17, "Checklists").
pub(super) fn note(ctx: &egui::Context, deed: Deed) {
    coach::note(ctx, deed);
}

/// Called after the field is drawn and before the info box: marks the
/// areas of the field that a step points at (the local player's deploy
/// zone, the opponent's, the first own pack that can level) and keeps the
/// panel's place in the painting order, over the field and under the info
/// box. Outside the tutorial it does nothing.
pub(super) fn after_field(
    ui: &Ui,
    build: &Build<'_>,
    projection: Option<Projection>,
    field: Rect,
) -> Slot {
    if let Some(projection) = projection {
        let mark = |target: Target, area: sim::Rect| {
            coach::mark(ui, target, on_screen(projection, area, field));
        };
        let ctx = ui.ctx();
        if coach::points_at(ctx, Target::DeployZone)
            && let Some(seat) = build.seat
        {
            mark(Target::DeployZone, seat.deploy_zone);
        }
        if coach::points_at(ctx, Target::EnemyZone) {
            let seats = layout(build.state().layout).seats;
            if let Some(seat) = seats.iter().find(|seat| seat.slot != build.slot()) {
                mark(Target::EnemyZone, seat.deploy_zone);
            }
        }
        if coach::points_at(ctx, Target::LevelPack) {
            let pack = build
                .planning
                .packs
                .iter()
                .find(|pack| pack.owner == build.slot() && build.level_mark(pack).can_level);
            if let Some(pack) = pack {
                mark(
                    Target::LevelPack,
                    pack_box(pack.kind, pack.centre, pack.rotated),
                );
            }
        }
    }
    coach::reserve(ui)
}

/// Called after the info box is drawn and before the toolbar: marks the
/// info box, at `info_box` when it shows, and adds the coach panel at
/// `slot`, a stop after the field and the info box. Returns where the
/// panel is.
pub(super) fn after_info_box(
    ui: &mut Ui,
    out: &mut UiOutput,
    slot: Slot,
    field: Rect,
    info_box: Option<Rect>,
    zoom: f32,
) -> Option<Rect> {
    if let Some(info_box) = info_box {
        coach::mark(ui, Target::InfoBox, info_box);
    }
    coach::panel(ui, out, slot, field, info_box, zoom)
}

/// Where a rectangle of the ground is drawn: the box around its four
/// corners as the camera shows them, cut at the arena view's edges.
fn on_screen(projection: Projection, area: sim::Rect, field: Rect) -> Rect {
    let corners = [
        (area.min.x, area.min.y),
        (area.max.x, area.min.y),
        (area.max.x, area.max.y),
        (area.min.x, area.max.y),
    ];
    let mut rect = Rect::NOTHING;
    for (x, y) in corners {
        rect.extend_with(projection.to_screen(WorldPoint {
            x: world_units(x),
            y: world_units(y),
        }));
    }
    rect.intersect(field.shrink(VIEW_INSET_POINTS))
}
