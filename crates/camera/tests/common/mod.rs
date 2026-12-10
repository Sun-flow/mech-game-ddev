//! Shared values for the camera tests: the `duel` layout of SPECS.md section
//! 12.5, the default settings of section 12.11, and comparisons with a
//! tolerance.

#![allow(
    dead_code,
    reason = "each test file uses a different part of these helpers"
)]

use camera::{
    Camera, CameraFrame, CameraInput, CameraSettings, Eased, Scene, ScreenPoint, ViewRect,
    WorldPoint, WorldRect,
};

/// The `duel` arena: 960 along x by 1,680 along y (section 12.5).
pub const ARENA: WorldRect = rect(0.0, 960.0, 0.0, 1680.0);

/// The window of the tests, in logical pixels: the default window size of
/// section 12.11, with nothing docked.
pub const WINDOW: ViewRect = ViewRect {
    x: 0.0,
    y: 0.0,
    width: 1280.0,
    height: 720.0,
};

/// An arena view with panels docked at the left and the top of [`WINDOW`].
pub const DOCKED_VIEW: ViewRect = ViewRect {
    x: 200.0,
    y: 40.0,
    width: 1080.0,
    height: 640.0,
};

/// A rectangle given as x from, x to, y from, y to, as section 12.5 writes
/// the deploy zones.
pub const fn rect(x_from: f32, x_to: f32, y_from: f32, y_to: f32) -> WorldRect {
    WorldRect {
        min: WorldPoint {
            x: x_from,
            y: y_from,
        },
        max: WorldPoint { x: x_to, y: y_to },
    }
}

pub const fn world(x: f32, y: f32) -> WorldPoint {
    WorldPoint { x, y }
}

pub const fn screen(x: f32, y: f32) -> ScreenPoint {
    ScreenPoint { x, y }
}

pub const fn view(x: f32, y: f32, width: f32, height: f32) -> ViewRect {
    ViewRect {
        x,
        y,
        width,
        height,
    }
}

/// The scene of a seat of `duel` (section 12.5).
pub fn duel_scene(slot: u8) -> Scene {
    match slot {
        0 => Scene {
            arena: ARENA,
            zone: rect(0.0, 480.0, 0.0, 1680.0),
            up: world(1.0, 0.0),
        },
        _ => Scene {
            arena: ARENA,
            zone: rect(480.0, 960.0, 0.0, 1680.0),
            up: world(-1.0, 0.0),
        },
    }
}

/// A scene whose starting direction is the world's own up (-y), so that its
/// starting rotation is 0: the `duel` arena and seat 0's zone, unturned.
pub fn upright_scene() -> Scene {
    Scene {
        arena: ARENA,
        zone: rect(0.0, 480.0, 0.0, 1680.0),
        up: world(0.0, -1.0),
    }
}

/// The default camera settings of section 12.11: pan and zoom speed 100%,
/// rotation 90 degrees per second, easing 100 ms, edge scrolling off,
/// reduced motion off.
pub fn default_settings() -> CameraSettings {
    CameraSettings {
        pan_speed: 1.0,
        zoom_speed: 1.0,
        rotation_speed: 90_f32.to_radians(),
        easing_s: 0.1,
        edge_scrolling: false,
        reduced_motion: false,
    }
}

/// The default settings with easing 0: current = target at once.
pub fn no_easing() -> CameraSettings {
    CameraSettings {
        easing_s: 0.0,
        ..default_settings()
    }
}

/// One frame in [`WINDOW`].
pub fn frame(scene: Scene, view: ViewRect, settings: CameraSettings, dt: f32) -> CameraFrame {
    CameraFrame {
        scene,
        view,
        window_width: WINDOW.width,
        window_height: WINDOW.height,
        settings,
        dt,
    }
}

pub fn settled<T: Copy>(value: T) -> Eased<T> {
    Eased {
        current: value,
        target: value,
    }
}

/// A started camera moved to a focus, view height and rotation, each with
/// its current value equal to its target.
pub fn at_rest(
    scene: &Scene,
    view: ViewRect,
    focus: WorldPoint,
    view_height: f32,
    rotation: f32,
) -> Camera {
    let mut camera = Camera::start(scene, view);
    camera.focus = settled(focus);
    camera.view_height = settled(view_height);
    camera.rotation = settled(rotation);
    camera
}

/// No camera action: what the camera gets while a menu has the input.
pub fn no_input() -> CameraInput {
    CameraInput::default()
}

pub fn view_centre(view: ViewRect) -> ScreenPoint {
    screen(view.x + view.width / 2.0, view.y + view.height / 2.0)
}

pub fn assert_near(actual: f32, expected: f32, tolerance: f32, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} is not within {tolerance} of {expected}"
    );
}

pub fn assert_world_near(actual: WorldPoint, expected: WorldPoint, tolerance: f32, what: &str) {
    let distance = (actual.x - expected.x).hypot(actual.y - expected.y);
    assert!(
        distance <= tolerance,
        "{what}: {actual:?} is {distance} from {expected:?}, more than {tolerance}"
    );
}

pub fn assert_screen_near(actual: ScreenPoint, expected: ScreenPoint, tolerance: f32, what: &str) {
    let distance = (actual.x - expected.x).hypot(actual.y - expected.y);
    assert!(
        distance <= tolerance,
        "{what}: {actual:?} is {distance} from {expected:?}, more than {tolerance}"
    );
}

/// Asserts that two angles name the same direction.
pub fn assert_same_angle(actual: f32, expected: f32, what: &str) {
    let difference = (actual - expected).sin().abs() + ((actual - expected).cos() - 1.0).abs();
    assert!(
        difference < 1e-5,
        "{what}: angle {actual} is not the same direction as {expected}"
    );
}

pub fn difference(to: WorldPoint, from: WorldPoint) -> WorldPoint {
    world(to.x - from.x, to.y - from.y)
}

pub fn length(vector: WorldPoint) -> f32 {
    vector.x.hypot(vector.y)
}

/// Asserts that the eased values (focus, view height, rotation), the tilt
/// and the grabbed point of two cameras are the same.
pub fn assert_same_view(actual: &Camera, expected: &Camera, what: &str) {
    assert_eq!(actual.focus, expected.focus, "{what}: focus");
    assert_eq!(
        actual.view_height, expected.view_height,
        "{what}: view height"
    );
    assert_eq!(actual.rotation, expected.rotation, "{what}: rotation");
    assert_eq!(actual.tilt, expected.tilt, "{what}: tilt");
    assert_eq!(actual.grabbed, expected.grabbed, "{what}: grabbed point");
}
