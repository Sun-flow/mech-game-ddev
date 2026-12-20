//! Numbers, geometry, the generator and the identifiers (SPECS.md sections
//! 6.2 to 6.4).

mod fx;
mod geom;
mod ids;
mod rng;

pub use fx::Fx;
pub(crate) use fx::Ratio;
pub use geom::Rect;
pub use geom::Vec2;
pub(crate) use geom::cell_along;
pub(crate) use geom::closer_than;
pub(crate) use geom::cross_raw;
pub(crate) use geom::dist_sq;
pub(crate) use geom::len;
pub(crate) use geom::raw_delta;
pub(crate) use geom::step_towards;
pub(crate) use geom::within;
pub use ids::PackId;
pub use ids::ProjectileId;
pub use ids::Slot;
pub use ids::TeamId;
pub use ids::UnitId;
pub use rng::Rng;
pub use rng::split_mix_64;
