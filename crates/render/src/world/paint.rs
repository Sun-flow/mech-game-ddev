//! The pure layer's entry: one frame of the world as a draw list, in the
//! order it is painted: the ground's marks, then what stands on it, then
//! what is drawn over it.

use super::arena::{self, ArenaPlan};
use super::battle;
use super::beacon;
use super::canvas::{Canvas, ClipRect, DrawList, ScreenTransform, Vertex};
use super::debug;
use super::memory::Memory;
use super::planning;
use super::unit_look::{UnitLooks, team_paint};
use crate::frame::{FrameInput, Scene};

/// The world of `input` on a surface of `surface` (width, height) physical
/// pixels, as a draw list; `None` when nothing is drawn: no world, or no
/// arena view left on the surface. The painter's memory takes in the frame
/// either way, so a battle's marks keep their time. The list is built in
/// the storage of `spare`, which is taken when a list is made; what it held
/// is dropped.
pub(super) fn paint(
    input: &FrameInput<'_>,
    surface: [u32; 2],
    memory: &mut Memory,
    looks: &mut UnitLooks,
    spare: &mut Vec<Vertex>,
) -> Option<DrawList> {
    let Some(world) = &input.world else {
        memory.forget();
        return None;
    };
    match &world.scene {
        Scene::Planning(_) => memory.forget(),
        Scene::Battle(scene) => memory.take_frame(scene, input.now_ms),
    }
    let clip = ClipRect::of_view(input.view, input.scale_factor, surface)?;
    let transform = ScreenTransform::new(input.camera, input.view, input.scale_factor)?;
    let mut canvas = Canvas::new(transform, input.scale_factor, clip, std::mem::take(spare));
    let arena = ArenaPlan::of(world);
    let weight = input.settings.team_patterns;
    arena::paint_backdrop(&mut canvas, &arena);
    arena::paint_edge(&mut canvas, &arena);
    match &world.scene {
        Scene::Planning(scene) => {
            if scene.grid {
                arena::paint_grid(&mut canvas, &arena);
            }
            arena::paint_lines(&mut canvas, &arena);
            arena::paint_walls(&mut canvas, &arena);
            planning::paint(&mut canvas, looks, memory, weight, world, scene, &arena);
        }
        Scene::Battle(scene) => {
            // Section 20.10: "on the lowest layer of the field".
            for player in &scene.state.players {
                if let Some(beacon) = &player.beacon {
                    let owner = team_paint(&world.team_entries, player.slot, 1.0);
                    beacon::paint_battle_band(&mut canvas, beacon, owner.fill.rgb(), &arena);
                }
            }
            debug::paint_under(&mut canvas, scene.state, &input.debug);
            arena::paint_lines(&mut canvas, &arena);
            arena::paint_walls(&mut canvas, &arena);
            let units = battle::place_units(scene, memory, arena.centre());
            battle::paint(
                &mut canvas,
                looks,
                memory,
                world,
                scene,
                &units,
                input.settings,
            );
            debug::paint_over(&mut canvas, world, scene, &units, &input.debug);
        }
    }
    Some(canvas.finish())
}
