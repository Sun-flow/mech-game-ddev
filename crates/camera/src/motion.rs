//! Start, recentre, and one frame of zoom, pan, rotation and easing (SPECS.md
//! section 10.12).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 7 fills them"
)]

use crate::value::{Camera, CameraFrame, CameraInput, Scene, ViewRect};

/// Wheel notches for a touchpad scroll: 40 pixels of scrolling count as one
/// notch.
pub fn notches_from_scroll_pixels(pixels: f32) -> f32 {
    todo!()
}

impl Camera {
    /// "Start": the camera when a match or a replay starts: focus on the
    /// centre of the local player's deploy zone, rotation at the seat's
    /// starting direction, view height at the zone fit; current values equal
    /// to their targets.
    pub fn start(scene: &Scene, view: ViewRect) -> Camera {
        todo!()
    }

    /// `camera.recentre`: shows the whole field: target focus on the centre
    /// of the arena, target view height at the arena fit, rotation unchanged.
    pub fn recentre(&mut self, scene: &Scene, view: ViewRect) {
        todo!()
    }

    /// One frame. Held actions and presses move the targets first (zoom, pan
    /// by keys and by the edge, pan by dragging, rotation, recentre, reset
    /// rotation), the target view height is clamped to its limits and the
    /// target focus to its bounds, and then every current value eases towards
    /// its target by the fraction 1 - exp(-dt / tau). It uses real elapsed
    /// time, so it is independent of the frame rate and of the simulation
    /// rate (CA3).
    pub fn update(&mut self, input: &CameraInput, frame: &CameraFrame) {
        todo!()
    }
}
