//! Numbers, geometry, the generator and the identifiers (SPECS.md sections
//! 6.2 to 6.4).

mod fx;
mod geom;
mod ids;
mod rng;

pub use fx::Fx;
pub(crate) use fx::Ratio;
pub use geom::{Rect, Vec2};
pub(crate) use geom::{closer_than, dist_sq, len, step_towards, within};
pub use ids::{PackId, ProjectileId, Slot, TeamId, UnitId};
pub use rng::Rng;
