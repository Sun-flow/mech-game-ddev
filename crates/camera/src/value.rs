//! The camera value and what it is given each frame (SPECS.md section 10.12).
//!
//! Plain data: this file has no behaviour.

/// A point on the ground, or a direction, in world units: the arena's own
/// frame, x to the right and y downward (section 12.5).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct WorldPoint {
    /// The x coordinate.
    pub x: f32,
    /// The y coordinate.
    pub y: f32,
}

/// A point of the window, in logical pixels from its top left corner, y
/// downward.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ScreenPoint {
    /// The x coordinate.
    pub x: f32,
    /// The y coordinate.
    pub y: f32,
}

/// A rectangle on the ground: the arena, or a deploy zone.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct WorldRect {
    /// The corner with the smallest x and y.
    pub min: WorldPoint,
    /// The corner with the largest x and y.
    pub max: WorldPoint,
}

/// The arena view: the rectangle of the window that the screen's docked
/// panels leave free, which the interface reports each frame (the whole
/// window when nothing is docked). In logical pixels. The focus point is
/// drawn at its centre.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ViewRect {
    /// The left edge.
    pub x: f32,
    /// The top edge.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

/// A value that eases: each frame the current value moves towards the
/// target.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Eased<T> {
    /// What is drawn now.
    pub current: T,
    /// Where it is heading. Held actions move the targets.
    pub target: T,
}

/// The camera value (section 10.12, "Value").
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Camera {
    /// The focus point on the ground, in world units.
    pub focus: Eased<WorldPoint>,
    /// The view height: how many world units the height of the view shows.
    pub view_height: Eased<f32>,
    /// The rotation about the vertical axis, in radians. A positive angle
    /// turns the field counter-clockwise on the screen.
    pub rotation: Eased<f32>,
    /// The tilt: always 0, straight down, in the first milestone.
    pub tilt: f32,
    /// While the middle button drags: the point of ground that was under the
    /// cursor when it was pressed, which stays under the cursor.
    pub grabbed: Option<WorldPoint>,
    /// While a zoom key is held: the seconds since its last zoom step. A
    /// held zoom key repeats 8 times a second.
    pub zoom_held_s: f32,
}

/// What the camera needs to know about the match: fixed from the start of a
/// match to its end.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Scene {
    /// The arena rectangle, from (0, 0) to its width and height.
    pub arena: WorldRect,
    /// The local player's deploy zone.
    pub zone: WorldRect,
    /// The seat's starting direction: the world direction that points up the
    /// screen (section 12.5), so that the player's own half is at the bottom.
    pub up: WorldPoint,
}

/// The camera's part of the client settings (section 12.11), in the camera's
/// own units. `game` converts them, because this crate does not know the
/// `settings` crate.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CameraSettings {
    /// The pan speed setting as a factor: 1.0 for 100%.
    pub pan_speed: f32,
    /// The zoom speed setting as a factor: 1.0 for 100%.
    pub zoom_speed: f32,
    /// The rotation speed setting, in radians per second.
    pub rotation_speed: f32,
    /// The camera easing setting, in seconds; 0 is no easing.
    pub easing_s: f32,
    /// Whether edge scrolling is on.
    pub edge_scrolling: bool,
    /// Whether reduced motion is on: current = target at once (W5).
    pub reduced_motion: bool,
}

/// The camera actions of one frame, as the input layer hands them over. The
/// default is no input, which is what the camera gets while a menu, a dialog
/// or a text field has the input (W6).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CameraInput {
    /// `camera.pan_up` is held.
    pub pan_up: bool,
    /// `camera.pan_down` is held.
    pub pan_down: bool,
    /// `camera.pan_left` is held.
    pub pan_left: bool,
    /// `camera.pan_right` is held.
    pub pan_right: bool,
    /// `camera.rotate_left` is held.
    pub rotate_left: bool,
    /// `camera.rotate_right` is held.
    pub rotate_right: bool,
    /// `camera.zoom_in` is held.
    pub zoom_in: bool,
    /// `camera.zoom_out` is held.
    pub zoom_out: bool,
    /// Wheel notches since the last frame; positive zooms in. Fractions come
    /// from a touchpad ([`crate::notches_from_scroll_pixels`]).
    pub zoom_notches: f32,
    /// `camera.recentre` was pressed.
    pub recentre: bool,
    /// `camera.reset_rotation` was pressed.
    pub reset_rotation: bool,
    /// While the middle button is held: where the cursor is.
    pub drag: Option<ScreenPoint>,
    /// Where the cursor is, when it is inside the window: for edge
    /// scrolling.
    pub cursor: Option<ScreenPoint>,
}

/// Everything about one frame that is not input.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CameraFrame {
    /// The match.
    pub scene: Scene,
    /// The arena view this frame.
    pub view: ViewRect,
    /// The window's width in logical pixels, for edge scrolling.
    pub window_width: f32,
    /// The window's height in logical pixels.
    pub window_height: f32,
    /// The settings.
    pub settings: CameraSettings,
    /// The real time since the last frame, in seconds.
    pub dt: f32,
}
