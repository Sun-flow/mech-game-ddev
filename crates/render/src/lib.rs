//! The wgpu renderer, and the two tables that say how things look (SPECS.md
//! sections 5.1, 12.6 and 12.9).
//!
//! This crate creates the graphics device and surface for the window `game`
//! hands it, and draws everything that lives in the world: ground, grid,
//! centre and deploy-zone lines, walls, units with their patterns, health
//! bars, barrier rings, projectiles, splash and death marks, hit flashes,
//! the mark of a pack that can still be moved, the selection, packs dragged
//! over an invalid spot, and the debug views. What lives on the screen
//! (panels, cards, text, the labels of packs) is `ui`'s.
//!
//! It knows `sim` (read-only types), `camera` and `settings`, and neither
//! `session` nor `protocol`: each frame `game` hands it the battle state and
//! the draft plan as `sim` values, the camera and the settings (section 5.4,
//! step 5). Nothing here can change the simulation (CA4, ST5).
//!
//! # Modules and the packages that own them
//!
//! Package 2 wrote every public type and signature. Each later package fills
//! in the bodies of its own files and changes nothing outside them; it may
//! add private submodules beneath a file it owns. An interface changes only
//! in a pull request of its own (section 15.6).
//!
//! | Module | Holds | Package |
//! | --- | --- | --- |
//! | [`frame`] | What the renderer is handed each frame: plain data | 2 |
//! | [`look`] | The look table (section 12.9): its types here, its rows in `look/rows.rs` | 2, rows 11 |
//! | [`team`] | The team table (section 12.6): its types here, its rows in `team/rows.rs` | 2, rows 11 |
//! | `mesh` | Triangles from outlines: the building blocks of both tables' shapes, patterns and rims | 11 |
//! | `device` | The graphics device and surface, and the frame that is drawn into | 11 |
//! | `world` | Drawing the world | 28 |
//!
//! The two tables are the only place that says how a unit kind or a team is
//! drawn (UI8, UI9). `ui` reads them, and nothing else of this crate, for
//! its kind icons and team swatches, so a changed row changes both.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod device;
pub mod frame;
pub mod look;
mod mesh;
pub mod team;
mod world;

pub use device::Frame;
pub use device::Renderer;
pub use device::RendererError;
pub use device::SurfaceSize;
pub use frame::FrameInput;
pub use world::WorldPainter;
