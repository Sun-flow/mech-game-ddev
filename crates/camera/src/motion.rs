//! Start, recentre, and one frame of zoom, pan, rotation and easing (SPECS.md
//! section 10.12).

use std::f32::consts::TAU;

use crate::projection::{
    arena_fit, screen_to_world, side_fit, side_focus, start_rotation, view_centre, zone_fit,
};
use crate::value::{
    Camera, CameraFrame, CameraInput, CameraSettings, Eased, Scene, ScreenPoint, ViewRect,
    WorldPoint, WorldRect,
};

/// Scrolling, in pixels, that counts as one wheel notch on a touchpad.
const SCROLL_PIXELS_PER_NOTCH: f32 = 40.0;
/// The view height's factor for one notch in, at zoom speed 100%.
const ZOOM_IN_FACTOR: f32 = 4.0 / 5.0;
/// The time between the steps of a held zoom key: 8 a second.
const ZOOM_REPEAT_S: f32 = 1.0 / 8.0;
/// The closest zoom is the arena fit divided by this (A139).
const ZOOM_IN_RANGE: f32 = 10.0;
/// The farthest zoom is the arena fit times this (A139).
const ZOOM_OUT_RANGE: f32 = 1.5;
/// Pan speed at 100%, in view heights a second.
const PAN_VIEW_HEIGHTS_PER_S: f32 = 0.8;
/// Edge scrolling works within this many logical pixels of the window edge.
const EDGE_SCROLL_PX: f32 = 8.0;
/// The focus bounds: the arena grown on each side by this share of its size.
const FOCUS_BOUND_GROWTH: f32 = 0.2;
/// tau is the easing setting divided by this.
const EASING_SETTING_PER_TAU: f32 = 3.0;

/// Wheel notches for a touchpad scroll: 40 pixels of scrolling count as one
/// notch.
pub fn notches_from_scroll_pixels(pixels: f32) -> f32 {
    pixels / SCROLL_PIXELS_PER_NOTCH
}

impl Camera {
    /// "Start": the camera when a match or a replay starts: focus on the
    /// centre of the local player's deploy zone, rotation at the seat's
    /// starting direction, view height at the zone fit; current values equal
    /// to their targets.
    pub fn start(scene: &Scene, view: ViewRect) -> Camera {
        Camera {
            focus: settled(rect_centre(scene.zone)),
            view_height: settled(zone_fit(scene, view)),
            rotation: settled(start_rotation(scene)),
            tilt: 0.0,
            grabbed: None,
            zoom_held_s: ZOOM_REPEAT_S,
        }
    }

    /// "Start" in a free-for-all (section 16.8, Q323): as [`Camera::start`],
    /// but on the local player's side of the field: focus halfway between
    /// the centre of their deploy zone and the centre of the arena, view
    /// height at the side fit, which shows the zone and the lane in front
    /// of it to the arena's centre.
    pub fn start_on_side(scene: &Scene, view: ViewRect) -> Camera {
        Camera {
            focus: settled(side_focus(scene)),
            view_height: settled(side_fit(scene, view)),
            ..Camera::start(scene, view)
        }
    }

    /// Section 16.8 (Q323): a free-for-all's Build screen after the first
    /// eases back to the side view of [`Camera::start_on_side`]: target
    /// focus and view height as there, rotation unchanged.
    pub fn show_side(&mut self, scene: &Scene, view: ViewRect) {
        self.focus.target = side_focus(scene);
        self.view_height.target = side_fit(scene, view);
    }

    /// `camera.recentre`: shows the whole field: target focus on the centre
    /// of the arena, target view height at the arena fit, rotation unchanged.
    pub fn recentre(&mut self, scene: &Scene, view: ViewRect) {
        self.focus.target = rect_centre(scene.arena);
        self.view_height.target = arena_fit(scene, view);
    }

    /// One frame. Held actions and presses move the targets first (zoom, pan
    /// by keys and by the edge, pan by dragging, rotation, recentre, reset
    /// rotation), the target view height is clamped to its limits and the
    /// target focus to its bounds, and then every current value eases towards
    /// its target by the fraction 1 - exp(-dt / tau). It uses real elapsed
    /// time, so it is independent of the frame rate and of the simulation
    /// rate (CA3). A drag sets the focus last, current and target alike, from
    /// the eased rotation and view height, so that the grabbed point is drawn
    /// under the cursor.
    pub fn update(&mut self, input: &CameraInput, frame: &CameraFrame) {
        let view = frame.view;
        if view.width <= 0.0 || view.height <= 0.0 {
            return;
        }
        let scene = &frame.scene;
        let dt = frame.dt.max(0.0);
        self.grab_or_release(input.drag, view);
        self.zoom(input, frame.settings.zoom_speed, dt);
        if input.drag.is_none() {
            self.pan(input, frame);
        }
        self.rotate(input, &frame.settings, dt);
        if input.recentre {
            self.recentre(scene, view);
        }
        if input.reset_rotation {
            self.reset_rotation(scene);
        }
        self.clamp_view_height(scene, view);
        self.focus.target = clamp_point(self.focus.target, focus_bounds(scene.arena));
        self.ease(easing_fraction(&frame.settings, dt));
        self.unwind_rotation();
        if let Some(cursor) = input.drag {
            self.follow_drag(cursor, frame);
        }
    }

    /// Grabs the ground under the cursor when the middle button is pressed,
    /// with the values drawn last frame, and lets go when it is released.
    fn grab_or_release(&mut self, drag: Option<ScreenPoint>, view: ViewRect) {
        match drag {
            None => self.grabbed = None,
            Some(cursor) => {
                if self.grabbed.is_none() {
                    self.grabbed = Some(screen_to_world(self, view, cursor));
                }
            }
        }
    }

    /// Multiplies the target view height by 4/5 a notch or zoom-key step in
    /// (5/4 out), raised to the zoom speed.
    fn zoom(&mut self, input: &CameraInput, zoom_speed: f32, dt: f32) {
        let key_steps = self.held_zoom_key_steps(input, dt);
        let notches = input.zoom_notches + key_steps;
        self.view_height.target *= ZOOM_IN_FACTOR.powf(zoom_speed * notches);
    }

    /// The zoom-key steps of this frame, in notches (positive in). A press
    /// steps at once; a held key steps again every 1/8 s. While no zoom key
    /// is held, `zoom_held_s` rests at 1/8 s, so the next press is due a
    /// step.
    fn held_zoom_key_steps(&mut self, input: &CameraInput, dt: f32) -> f32 {
        if !input.zoom_in && !input.zoom_out {
            self.zoom_held_s = ZOOM_REPEAT_S;
            return 0.0;
        }
        let steps = if self.zoom_held_s >= ZOOM_REPEAT_S {
            self.zoom_held_s = 0.0;
            1.0
        } else {
            self.zoom_held_s += dt;
            let steps = (self.zoom_held_s / ZOOM_REPEAT_S).floor();
            self.zoom_held_s -= steps * ZOOM_REPEAT_S;
            steps
        };
        steps * axis(input.zoom_in, input.zoom_out)
    }

    /// Moves the target focus along the screen directions of the held pan
    /// keys and of the window edge under the cursor, at 0.8 x the current
    /// view height a second, times the pan speed.
    fn pan(&mut self, input: &CameraInput, frame: &CameraFrame) {
        let edge = edge_scroll_direction(input.cursor, frame);
        let screen_x = (axis(input.pan_right, input.pan_left) + edge.x).clamp(-1.0, 1.0);
        let screen_y = (axis(input.pan_down, input.pan_up) + edge.y).clamp(-1.0, 1.0);
        let Some(direction) = self.world_direction_of_screen_step(screen_x, screen_y, frame.view)
        else {
            return;
        };
        let distance = PAN_VIEW_HEIGHTS_PER_S
            * self.view_height.current
            * frame.settings.pan_speed
            * frame.dt.max(0.0);
        self.focus.target.x += direction.x * distance;
        self.focus.target.y += direction.y * distance;
    }

    /// The unit world direction that a step on the screen points along,
    /// taken from the transform; `None` for no step.
    fn world_direction_of_screen_step(
        &self,
        screen_x: f32,
        screen_y: f32,
        view: ViewRect,
    ) -> Option<WorldPoint> {
        if screen_x == 0.0 && screen_y == 0.0 {
            return None;
        }
        let centre = view_centre(view);
        let stepped = ScreenPoint {
            x: centre.x + screen_x,
            y: centre.y + screen_y,
        };
        let from = screen_to_world(self, view, centre);
        let to = screen_to_world(self, view, stepped);
        let x = to.x - from.x;
        let y = to.y - from.y;
        let length = x.hypot(y);
        (length > 0.0).then(|| WorldPoint {
            x: x / length,
            y: y / length,
        })
    }

    /// Turns the target rotation at the rotation speed: `rotate_left`
    /// increases it, `rotate_right` decreases it.
    fn rotate(&mut self, input: &CameraInput, settings: &CameraSettings, dt: f32) {
        let turn = axis(input.rotate_left, input.rotate_right);
        self.rotation.target += turn * settings.rotation_speed * dt;
    }

    /// Sets the target rotation back to the seat's starting direction, the
    /// shorter way round from the rotation drawn now.
    fn reset_rotation(&mut self, scene: &Scene) {
        let current = self.rotation.current;
        let turn = start_rotation(scene) - current;
        self.rotation.target = current + turn - TAU * (turn / TAU).round();
    }

    /// Keeps the view height between the arena fit / 10 and 1.5 x the arena
    /// fit of this frame's view.
    fn clamp_view_height(&mut self, scene: &Scene, view: ViewRect) {
        let fit = arena_fit(scene, view);
        let farthest = fit * ZOOM_OUT_RANGE;
        let closest = fit / ZOOM_IN_RANGE;
        self.view_height.target = self.view_height.target.clamp(closest, farthest);
        self.view_height.current = self.view_height.current.clamp(closest, farthest);
    }

    /// Moves every current value towards its target by `fraction`.
    fn ease(&mut self, fraction: f32) {
        self.focus.current.x = eased(self.focus.current.x, self.focus.target.x, fraction);
        self.focus.current.y = eased(self.focus.current.y, self.focus.target.y, fraction);
        self.view_height.current =
            eased(self.view_height.current, self.view_height.target, fraction);
        self.rotation.current = eased(self.rotation.current, self.rotation.target, fraction);
    }

    /// Keeps the drawn rotation within half a turn of 0 by taking whole turns
    /// off both values, so that long turning loses no precision and the
    /// easing still goes the same way.
    fn unwind_rotation(&mut self) {
        let turns = (self.rotation.current / TAU).round();
        if turns != 0.0 {
            self.rotation.current -= turns * TAU;
            self.rotation.target -= turns * TAU;
        }
    }

    /// Puts the focus, current and target alike, where the grabbed ground is
    /// drawn under the cursor, kept inside the focus bounds.
    fn follow_drag(&mut self, cursor: ScreenPoint, frame: &CameraFrame) {
        let Some(grabbed) = self.grabbed else {
            return;
        };
        let under_cursor = screen_to_world(self, frame.view, cursor);
        let wanted = WorldPoint {
            x: grabbed.x - (under_cursor.x - self.focus.current.x),
            y: grabbed.y - (under_cursor.y - self.focus.current.y),
        };
        self.focus = settled(clamp_point(wanted, focus_bounds(frame.scene.arena)));
    }
}

/// The screen direction of edge scrolling: -1, 0 or 1 on each axis, while
/// edge scrolling is on and the cursor is inside the window within 8 logical
/// pixels of an edge.
fn edge_scroll_direction(cursor: Option<ScreenPoint>, frame: &CameraFrame) -> ScreenPoint {
    let still = ScreenPoint::default();
    if !frame.settings.edge_scrolling {
        return still;
    }
    let Some(cursor) = cursor else {
        return still;
    };
    let (width, height) = (frame.window_width, frame.window_height);
    let inside = (0.0..=width).contains(&cursor.x) && (0.0..=height).contains(&cursor.y);
    if !inside {
        return still;
    }
    ScreenPoint {
        x: axis(
            cursor.x >= width - EDGE_SCROLL_PX,
            cursor.x <= EDGE_SCROLL_PX,
        ),
        y: axis(
            cursor.y >= height - EDGE_SCROLL_PX,
            cursor.y <= EDGE_SCROLL_PX,
        ),
    }
}

/// 1 for the positive side held alone, -1 for the negative side alone, 0
/// for both or neither.
fn axis(positive: bool, negative: bool) -> f32 {
    f32::from(u8::from(positive)) - f32::from(u8::from(negative))
}

/// The share of the way to its target that a value moves this frame:
/// 1 - exp(-dt / tau) with tau = easing / 3, or all of it with easing 0 or
/// reduced motion (W5).
fn easing_fraction(settings: &CameraSettings, dt: f32) -> f32 {
    if settings.reduced_motion || settings.easing_s <= 0.0 {
        return 1.0;
    }
    let tau = settings.easing_s / EASING_SETTING_PER_TAU;
    1.0 - (-dt / tau).exp()
}

fn eased(current: f32, target: f32, fraction: f32) -> f32 {
    if fraction >= 1.0 {
        target
    } else {
        current + (target - current) * fraction
    }
}

fn settled<T: Copy>(value: T) -> Eased<T> {
    Eased {
        current: value,
        target: value,
    }
}

fn rect_centre(rectangle: WorldRect) -> WorldPoint {
    WorldPoint {
        x: (rectangle.min.x + rectangle.max.x) / 2.0,
        y: (rectangle.min.y + rectangle.max.y) / 2.0,
    }
}

/// The arena grown by 20% of its size on each side.
fn focus_bounds(arena: WorldRect) -> WorldRect {
    let grow_x = (arena.max.x - arena.min.x) * FOCUS_BOUND_GROWTH;
    let grow_y = (arena.max.y - arena.min.y) * FOCUS_BOUND_GROWTH;
    WorldRect {
        min: WorldPoint {
            x: arena.min.x - grow_x,
            y: arena.min.y - grow_y,
        },
        max: WorldPoint {
            x: arena.max.x + grow_x,
            y: arena.max.y + grow_y,
        },
    }
}

fn clamp_point(point: WorldPoint, bounds: WorldRect) -> WorldPoint {
    WorldPoint {
        x: point.x.clamp(bounds.min.x, bounds.max.x),
        y: point.y.clamp(bounds.min.y, bounds.max.y),
    }
}
