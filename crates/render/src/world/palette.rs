//! The colours and measures of the world that neither the look table nor
//! the team table holds, nor the planning colours `game` hands in. Section
//! 12.12 names only the ground, walls, the deploy-zone line and the death
//! mark; these come from the mockups that treemom approved
//! (`context/design/mockups/mocklib.py`), so each is said once, here.

use crate::look::Rgb;

/// Light marks on the ground: health bars, splash rings, the arc of a
/// barrier's HP, the ghost's outline, the cross of an invalid spot, the
/// edge of a wall, and the debug views' unit IDs and hit discs. The
/// mockups' text colour, `#E8ECF1`.
pub(super) const LIGHT: Rgb = Rgb::hex(0xE8ECF1);

/// The corner brackets of the selection: the mockups' focus colour.
pub(super) const SELECTION: Rgb = Rgb::hex(0xFFD23F);

/// The Build screen's grid lines: just lighter than the ground.
pub(super) const GRID: Rgb = Rgb::hex(0x262B33);

/// The arena's edge: the mockups' divider colour.
pub(super) const ARENA_EDGE: Rgb = Rgb::hex(0x3A424E);

/// The debug view of a distance field: a reachable cell, more opaque the
/// nearer it is to a source.
pub(super) const DEBUG_FIELD: Rgb = Rgb::hex(0x5AB0FF);

/// The debug view of a distance field: a cell no path reaches, or a
/// blocked one.
pub(super) const DEBUG_UNREACHED: Rgb = Rgb::hex(0xFF5C8A);

/// The debug view of the uniform grid.
pub(super) const DEBUG_GRID: Rgb = Rgb::hex(0xE8B84A);
