//! The camera value and its maths, with no window (SPECS.md section 10.12).
//!
//! The camera is a small value, in floats, entirely outside the simulation
//! (CA4): this crate depends on no other crate of the workspace, so no camera
//! call can reach `sim`. It is modelled as an orbit about a focus point on
//! the ground (CA5).
//!
//! Package 1 wrote every public type and signature. Package 7 owns the whole
//! crate and fills in every body. An interface changes only in a pull request
//! of its own (section 15.6).
//!
//! | Module | Holds |
//! | --- | --- |
//! | [`value`] | The camera value and what it is given each frame |
//! | [`projection`] | World to screen, screen to world, and the fit heights |
//! | [`motion`] | Start, recentre, and one frame of zoom, pan, rotation and easing |
//!
//! This crate never reads a clock (R5.3): the caller passes the real time
//! since the last frame.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub(crate) mod motion;
pub(crate) mod projection;
pub(crate) mod value;

pub use motion::notches_from_scroll_pixels;
pub use projection::arena_fit;
pub use projection::screen_to_world;
pub use projection::start_rotation;
pub use projection::world_to_screen;
pub use projection::world_to_screen_transform;
pub use projection::zone_fit;
pub use projection::{side_fit, side_focus};
pub use value::Camera;
pub use value::CameraFrame;
pub use value::CameraInput;
pub use value::CameraSettings;
pub use value::Eased;
pub use value::Scene;
pub use value::ScreenPoint;
pub use value::ViewRect;
pub use value::WorldPoint;
pub use value::WorldRect;
