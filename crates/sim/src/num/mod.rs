//! Numbers, geometry, the generator and the identifiers (SPECS.md sections
//! 6.2 to 6.4).
//!
//! Owned by package 3, which fills in every body in this folder.

mod fx;
mod geom;
mod ids;
mod rng;

pub use fx::{Fx, Ratio};
pub use geom::{Rect, Vec2, closer_than, dist_sq, isqrt, len, step_towards, within};
pub use ids::{PackId, ProjectileId, Slot, TeamId, UnitId};
pub use rng::Rng;
