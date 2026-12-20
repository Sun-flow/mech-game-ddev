//! World to screen, screen to world, and the fit heights (SPECS.md section
//! 10.12, "Projection" and "Fit heights").

use crate::value::{Camera, Scene, ScreenPoint, ViewRect, WorldPoint, WorldRect};

/// The margin the fit heights leave: this share of the view's width at the
/// left and at the right, and of its height at the top and at the bottom.
const FIT_MARGIN: f32 = 0.05;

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
    let pixels_per_unit = view.height / camera.view_height.current;
    // World and screen both have y downward, so a turn that looks
    // counter-clockwise on the screen takes (x, y) to
    // (x cos + y sin, -x sin + y cos).
    let (sin, cos) = camera.rotation.current.sin_cos();
    let xx = pixels_per_unit * cos;
    let xy = pixels_per_unit * sin;
    let yx = -pixels_per_unit * sin;
    let yy = pixels_per_unit * cos;
    let centre = view_centre(view);
    let focus = camera.focus.current;
    Affine {
        xx,
        xy,
        yx,
        yy,
        tx: centre.x - (xx * focus.x + xy * focus.y),
        ty: centre.y - (yx * focus.x + yy * focus.y),
    }
}

/// World to screen: a pure function of the camera's current values and the
/// view rectangle, used by drawing, picking and the drag box alike.
pub fn world_to_screen(camera: &Camera, view: ViewRect, point: WorldPoint) -> ScreenPoint {
    let transform = world_to_screen_transform(camera, view);
    ScreenPoint {
        x: transform.xx * point.x + transform.xy * point.y + transform.tx,
        y: transform.yx * point.x + transform.yy * point.y + transform.ty,
    }
}

/// Screen to world: the inverse of [`world_to_screen`]. Pan directions are
/// taken from this transform, never written by hand.
pub fn screen_to_world(camera: &Camera, view: ViewRect, point: ScreenPoint) -> WorldPoint {
    let transform = world_to_screen_transform(camera, view);
    let determinant = transform.xx * transform.yy - transform.xy * transform.yx;
    let x = point.x - transform.tx;
    let y = point.y - transform.ty;
    WorldPoint {
        x: (transform.yy * x - transform.xy * y) / determinant,
        y: (transform.xx * y - transform.yx * x) / determinant,
    }
}

/// The rotation that puts the scene's starting direction up the screen.
pub fn start_rotation(scene: &Scene) -> f32 {
    // The transform takes the unit direction (sin, -cos) to screen-up.
    scene.up.x.atan2(-scene.up.y)
}

/// The arena fit: the smallest view height at which the whole arena, at the
/// seat's starting rotation, fits in the view with a margin of 5% of the
/// view's width at the left and right and 5% of its height at the top and
/// bottom.
pub fn arena_fit(scene: &Scene, view: ViewRect) -> f32 {
    fit_height(scene.arena, start_rotation(scene), view)
}

/// The zone fit: the same as [`arena_fit`] for the local player's deploy
/// zone.
pub fn zone_fit(scene: &Scene, view: ViewRect) -> f32 {
    fit_height(scene.zone, start_rotation(scene), view)
}

/// Section 16.8 (Q323): the focus of a free-for-all's side view, halfway
/// between the centre of the local player's deploy zone and the centre of
/// the arena.
pub fn side_focus(scene: &Scene) -> WorldPoint {
    let zone = centre_of(scene.zone);
    let arena = centre_of(scene.arena);
    WorldPoint {
        x: (zone.x + arena.x) / 2.0,
        y: (zone.y + arena.y) / 2.0,
    }
}

/// Section 16.8 (Q323): the side fit, the smallest view height at which the
/// local player's deploy zone and the arena's centre point, together, fit
/// in the view about [`side_focus`] with the margins of the fit heights.
pub fn side_fit(scene: &Scene, view: ViewRect) -> f32 {
    let focus = side_focus(scene);
    let arena = centre_of(scene.arena);
    // The rectangle about the focus that holds the zone and the arena's
    // centre: as far from the focus on each side as the furthest of them.
    let half_x = (focus.x - scene.zone.min.x)
        .max(scene.zone.max.x - focus.x)
        .max((arena.x - focus.x).abs());
    let half_y = (focus.y - scene.zone.min.y)
        .max(scene.zone.max.y - focus.y)
        .max((arena.y - focus.y).abs());
    let around = WorldRect {
        min: WorldPoint {
            x: focus.x - half_x,
            y: focus.y - half_y,
        },
        max: WorldPoint {
            x: focus.x + half_x,
            y: focus.y + half_y,
        },
    };
    fit_height(around, start_rotation(scene), view)
}

/// The centre of a rectangle: where the camera's focus starts and resets
/// to, and what the side view is measured from.
pub(crate) fn centre_of(rectangle: WorldRect) -> WorldPoint {
    WorldPoint {
        x: (rectangle.min.x + rectangle.max.x) / 2.0,
        y: (rectangle.min.y + rectangle.max.y) / 2.0,
    }
}

/// The smallest view height at which a rectangle, turned by `rotation`, fits
/// inside the view's margins.
fn fit_height(rectangle: WorldRect, rotation: f32, view: ViewRect) -> f32 {
    let width = rectangle.max.x - rectangle.min.x;
    let height = rectangle.max.y - rectangle.min.y;
    let (sin, cos) = rotation.sin_cos();
    // The turned rectangle's extent along the screen's x and y, in world
    // units.
    let across = (cos * width).abs() + (sin * height).abs();
    let along = (sin * width).abs() + (cos * height).abs();
    let usable = 1.0 - 2.0 * FIT_MARGIN;
    let by_width = across * view.height / (usable * view.width);
    let by_height = along / usable;
    by_width.max(by_height)
}

/// The centre of the view, where the focus point is drawn.
pub(crate) fn view_centre(view: ViewRect) -> ScreenPoint {
    ScreenPoint {
        x: view.x + view.width / 2.0,
        y: view.y + view.height / 2.0,
    }
}
