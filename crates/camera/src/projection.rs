//! World to screen, screen to world, and the fit heights (SPECS.md section
//! 10.12, "Projection" and "Fit heights").

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 7 fills them"
)]

use crate::value::{Camera, Scene, ScreenPoint, ViewRect, WorldPoint};

/// The camera's transform as numbers: a world point (x, y) is drawn at
/// (`xx` x + `xy` y + `tx`, `yx` x + `yy` y + `ty`) in logical pixels. With
/// the tilt straight down the transform is exactly this, so drawing can hand
/// it to the graphics card.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Affine {
    /// Screen x per world x.
    pub xx: f32,
    /// Screen x per world y.
    pub xy: f32,
    /// Screen y per world x.
    pub yx: f32,
    /// Screen y per world y.
    pub yy: f32,
    /// Screen x of the world's origin.
    pub tx: f32,
    /// Screen y of the world's origin.
    pub ty: f32,
}

/// The world-to-screen transform of the camera's current values in a view.
pub fn world_to_screen_transform(camera: &Camera, view: ViewRect) -> Affine {
    todo!()
}

/// World to screen: a pure function of the camera's current values and the
/// view rectangle, used by drawing, picking and the drag box alike.
pub fn world_to_screen(camera: &Camera, view: ViewRect, point: WorldPoint) -> ScreenPoint {
    todo!()
}

/// Screen to world: the inverse of [`world_to_screen`]. Pan directions are
/// taken from this transform, never written by hand.
pub fn screen_to_world(camera: &Camera, view: ViewRect, point: ScreenPoint) -> WorldPoint {
    todo!()
}

/// The rotation that puts the scene's starting direction up the screen.
pub fn start_rotation(scene: &Scene) -> f32 {
    todo!()
}

/// The arena fit: the smallest view height at which the whole arena, at the
/// seat's starting rotation, fits in the view with a margin of 5% of the
/// view's width at the left and right and 5% of its height at the top and
/// bottom.
pub fn arena_fit(scene: &Scene, view: ViewRect) -> f32 {
    todo!()
}

/// The zone fit: the same as [`arena_fit`] for the local player's deploy
/// zone.
pub fn zone_fit(scene: &Scene, view: ViewRect) -> f32 {
    todo!()
}
