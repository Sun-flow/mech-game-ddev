//! SPECS.md sections 10.5 ("Controls", "Grabbing"), 10.12 and 10.17
//! through the whole frame: a press of the right or the middle button
//! goes to the camera and to the interface, as the window's event loop
//! hands it on. A click clears the selection, puts grabbed packs back or
//! turns them, and leaves the camera where it is; a drag moves the camera
//! and does none of those. The tutorial's camera checklist is ticked by
//! what the camera was given.

use std::sync::Arc;

use camera::{ScreenPoint, WorldPoint};
use egui_winit::egui::{self, PointerButton};
use render::frame::Scene;
use sim::{PackId, Vec2};

use super::{Rig, player_one, recording_rig};
use crate::logsink::test_support::Recording;

impl Rig {
    /// The cursor moves to `at`: the camera's input and the interface
    /// both learn it.
    fn point_at(&mut self, at: ScreenPoint) {
        self.core.cursor_moved(Some(at));
        self.events
            .push(egui::Event::PointerMoved(egui::pos2(at.x, at.y)));
    }

    /// A mouse button goes down or up at `at`, handed on as the window's
    /// event loop does: to the interface, and the middle and the right
    /// button to the camera's input too.
    fn button(&mut self, at: ScreenPoint, button: PointerButton, pressed: bool) {
        self.events.push(egui::Event::PointerButton {
            pos: egui::pos2(at.x, at.y),
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        match button {
            PointerButton::Middle => self.core.middle_button(pressed, false),
            PointerButton::Secondary => self.core.right_button(pressed, false),
            _ => {}
        }
    }

    /// A click: the button down and up at `at` with no movement between.
    fn click_at(&mut self, at: ScreenPoint, button: PointerButton) {
        self.point_at(at);
        self.frame();
        self.button(at, button, true);
        self.frame();
        self.button(at, button, false);
        self.frames(2);
    }

    /// A drag: the button down at `from`, the cursor moved to `to` over
    /// four frames, and the button up there.
    fn drag(&mut self, from: ScreenPoint, to: ScreenPoint, button: PointerButton) {
        self.point_at(from);
        self.frame();
        self.button(from, button, true);
        self.frame();
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            self.point_at(ScreenPoint {
                x: from.x + (to.x - from.x) * t,
                y: from.y + (to.y - from.y) * t,
            });
            self.frame();
        }
        self.button(to, button, false);
        self.frames(2);
    }

    fn selection(&self) -> Vec<PackId> {
        self.core.shown.world.selection.clone()
    }

    fn grabbed(&self) -> bool {
        self.core.shown.world.drag.is_some()
    }

    /// Where the first pack of the draft plan is on the screen.
    fn first_pack_at(&self) -> ScreenPoint {
        let centre = self.draft_packs()[0].centre;
        camera::world_to_screen(
            &self.core.camera,
            self.core.shown.arena_view,
            WorldPoint {
                x: world(centre.x),
                y: world(centre.y),
            },
        )
    }

    /// A point of open arena, clear of the pack and of the info box.
    fn open_arena(&self) -> ScreenPoint {
        let view = self.core.shown.arena_view;
        ScreenPoint {
            x: view.x + 30.0,
            y: view.y + view.height - 60.0,
        }
    }

    /// Where the renderer is handed the player's packs: each one's centre
    /// in the draft, moved by the offset of a drag that holds it.
    fn packs_drawn_at(&self) -> Vec<Vec2> {
        self.core.with_world(|input| {
            let world = input.world.as_ref().expect("the arena");
            let Scene::Planning(planning) = &world.scene else {
                panic!("the Build screen shows the packs being planned");
            };
            let packs = &planning.owner_after.expect("a seat").packs;
            packs
                .iter()
                .map(|pack| {
                    let id = PackId(pack.first_unit_id.0);
                    let drag = planning.drag.filter(|drag| drag.packs.contains(&id));
                    drag.map_or(pack.centre, |drag| pack.centre + drag.delta)
                })
                .collect()
        })
    }

    fn buy_chaff(&mut self) {
        let chaff = self
            .labels()
            .into_iter()
            .find(|label| label.starts_with("Chaff"))
            .map(str::to_string)
            .expect("the shop offers Chaff");
        self.activate(&chaff);
        self.frames(2);
    }
}

/// Whether the camera is where it was: the press of a click begins a drag
/// that keeps the ground under a cursor that does not move, which costs
/// a float's rounding and no more.
fn stays(now: (WorldPoint, f32, f32), before: (WorldPoint, f32, f32)) -> bool {
    (now.0.x - before.0.x).abs() < 0.01
        && (now.0.y - before.0.y).abs() < 0.01
        && now.1 == before.1
        && now.2 == before.2
}

/// A simulation number in world units, as the camera reads it.
fn world(value: sim::Fx) -> f32 {
    (f64::from(value.raw()) / f64::from(sim::Fx::ONE.raw())) as f32
}

/// A match against the AI in Build 1 with one pack of Chaff bought, which
/// is the selection.
fn with_a_pack() -> (Rig, Arc<Recording>) {
    let (mut rig, log) = recording_rig();
    rig.start_match_against_the_ai();
    rig.buy_chaff();
    assert_eq!(rig.selection().len(), 1, "buying selects the pack");
    (rig, log)
}

/// Section 10.5: a right click clears the selection, and the camera,
/// which the same press began to drag, stays where it is; a right drag
/// moves the camera and clears nothing.
#[test]
fn a_right_click_deselects_and_a_right_drag_pans() {
    let (mut rig, _log) = with_a_pack();
    let open = rig.open_arena();
    let before = rig.camera_target();
    rig.click_at(open, PointerButton::Secondary);
    assert!(rig.selection().is_empty(), "the click deselects");
    assert!(stays(rig.camera_target(), before), "and the camera stays");

    // On the pack itself too.
    rig.buy_chaff();
    assert_eq!(rig.selection().len(), 1);
    let on_pack = rig.first_pack_at();
    rig.click_at(on_pack, PointerButton::Secondary);
    assert!(rig.selection().is_empty());
    assert!(stays(rig.camera_target(), before));

    // A drag is the camera's.
    rig.buy_chaff();
    let selected = rig.selection();
    assert_eq!(selected.len(), 1);
    let to = ScreenPoint {
        x: open.x + 80.0,
        y: open.y - 40.0,
    };
    rig.drag(open, to, PointerButton::Secondary);
    assert!(!stays(rig.camera_target(), before), "the drag pans");
    assert_eq!(rig.selection(), selected, "and deselects nothing");
}

/// Section 10.5, "Grabbing": a right click while a pack is grabbed puts it
/// back and keeps the selection; a middle click turns it and keeps it
/// grabbed; neither moves the camera. A middle drag turns nothing.
#[test]
fn a_right_click_puts_a_grab_back_and_a_middle_click_turns_it() {
    let (mut rig, _log) = with_a_pack();
    let bought = rig.draft_packs()[0];
    let on_pack = rig.first_pack_at();
    let open = rig.open_arena();
    let before = rig.camera_target();
    // The pack is selected: a click on it grabs it.
    rig.click_at(on_pack, PointerButton::Primary);
    assert!(rig.grabbed());

    rig.click_at(on_pack, PointerButton::Middle);
    assert!(rig.grabbed(), "still grabbed");
    assert_ne!(rig.draft_packs()[0].rotated, bought.rotated, "turned");
    assert!(stays(rig.camera_target(), before));

    // A middle drag pans and turns nothing.
    let to = ScreenPoint {
        x: open.x + 80.0,
        y: open.y - 40.0,
    };
    rig.drag(open, to, PointerButton::Middle);
    assert!(rig.grabbed());
    assert_ne!(rig.draft_packs()[0].rotated, bought.rotated, "not again");
    let panned = rig.camera_target();
    assert!(!stays(panned, before));

    rig.click_at(to, PointerButton::Secondary);
    assert!(!rig.grabbed(), "put back");
    assert_eq!(rig.selection().len(), 1, "the selection stays");
    assert_eq!(rig.draft_packs()[0].centre, bought.centre, "where it was");
    assert!(stays(rig.camera_target(), panned));
}

/// Section 10.5: a middle click while a pack is dragged with the left
/// button held turns it; the drag goes on and ends where the left button
/// is let go.
#[test]
fn a_middle_click_turns_a_pack_that_is_dragged() {
    let (mut rig, _log) = with_a_pack();
    let bought = rig.draft_packs()[0];
    let from = rig.first_pack_at();
    let before = rig.camera_target();
    rig.point_at(from);
    rig.frame();
    rig.button(from, PointerButton::Primary, true);
    rig.frame();
    let to = ScreenPoint {
        x: from.x + 60.0,
        y: from.y,
    };
    for step in 1..=4 {
        rig.point_at(ScreenPoint {
            x: from.x + 15.0 * step as f32,
            y: from.y,
        });
        rig.frame();
    }
    assert!(rig.grabbed(), "a drag is under way");
    rig.button(to, PointerButton::Middle, true);
    rig.frame();
    rig.button(to, PointerButton::Middle, false);
    rig.frames(2);
    assert_ne!(rig.draft_packs()[0].rotated, bought.rotated, "turned");
    assert!(rig.grabbed(), "the drag goes on");
    assert!(stays(rig.camera_target(), before), "the camera stays");
    rig.button(to, PointerButton::Primary, false);
    rig.frames(3);
    assert!(!rig.grabbed());
    assert_ne!(rig.draft_packs()[0].centre, bought.centre, "dropped there");
}

/// Section 10.5, "Controls": a pack let go of is drawn where it was let go
/// from that very frame on, and no frame shows it at its old place: after a
/// drag, and after the click that places a grabbed pack.
#[test]
fn a_pack_let_go_is_never_drawn_at_its_old_place() {
    let (mut rig, _log) = with_a_pack();
    let bought = rig.draft_packs()[0].centre;
    let from = rig.first_pack_at();
    let to = ScreenPoint {
        x: from.x + 60.0,
        y: from.y,
    };
    rig.point_at(from);
    rig.frame();
    rig.button(from, PointerButton::Primary, true);
    rig.frame();
    for x in [from.x + 30.0, to.x] {
        rig.point_at(ScreenPoint { x, y: to.y });
        rig.frame();
    }
    let dropped = rig.packs_drawn_at();
    assert_ne!(dropped, [bought], "it follows the drag");
    rig.button(to, PointerButton::Primary, false);
    for frame in 0..4 {
        rig.frame();
        assert_eq!(rig.packs_drawn_at(), dropped, "frame {frame} after it");
    }
    assert!(!rig.grabbed());
    assert_eq!(rig.draft_packs()[0].centre, dropped[0]);

    // Grabbed with a click, it is carried back and placed with another.
    rig.click_at(to, PointerButton::Primary);
    assert!(rig.grabbed());
    rig.point_at(from);
    rig.frame();
    let placed = rig.packs_drawn_at();
    assert_ne!(placed, dropped, "it follows the cursor");
    rig.button(from, PointerButton::Primary, true);
    rig.frame();
    rig.button(from, PointerButton::Primary, false);
    for frame in 0..4 {
        rig.frame();
        assert_eq!(rig.packs_drawn_at(), placed, "frame {frame} after it");
    }
    assert!(!rig.grabbed());
    assert_eq!(rig.draft_packs()[0].centre, placed[0]);
}

/// Section 10.17, step 2: the rows of the camera checklist are ticked by
/// what the camera was given, through the keys and the mouse as the
/// player uses them, and "Next", offered with the fifth,
/// ends the step.
#[test]
fn the_tutorials_camera_checklist_is_ticked_by_the_camera() {
    let log = Arc::new(Recording::default());
    let mut rig = Rig::with(log, None, player_one(), false);
    rig.activate("Play the tutorial");
    rig.frames(2);
    rig.activate("Next");
    assert!(rig.shows("Tutorial · step 2 of 14"), "{:?}", rig.texts);
    let open = rig.open_arena();
    rig.point_at(open);
    rig.frame();

    // W pans, Q turns, held over a frame.
    for (key, egui_key) in [("KeyW", egui::Key::W), ("KeyQ", egui::Key::Q)] {
        let _ = rig.hold(key, egui_key);
        rig.frames(2);
        rig.release(key, egui_key);
        rig.frames(2);
    }
    // The wheel zooms.
    rig.core.wheel(1.0, false);
    rig.frames(2);
    // A right click is no drag.
    rig.click_at(open, PointerButton::Secondary);
    // Space shows the whole field.
    let _ = rig.press("Space", egui::Key::Space, false);
    rig.frames(2);
    assert!(
        rig.shows("Tutorial · step 2 of 14"),
        "four rows are done, and the click was no drag: {:?}",
        rig.texts
    );
    // A drag with the right button.
    let to = ScreenPoint {
        x: open.x + 80.0,
        y: open.y - 40.0,
    };
    rig.drag(open, to, PointerButton::Secondary);
    rig.frames(2);
    assert!(rig.shows("Tutorial · step 2 of 14"), "{:?}", rig.texts);
    rig.activate("Next");
    rig.frames(2);
    assert!(rig.shows("Tutorial · step 3 of 14"), "{:?}", rig.texts);
}
