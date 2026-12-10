//! The pack table (SPECS.md section 12.2).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 4 fills them"
)]

use super::UnitKind;
use crate::num::Fx;

/// One row of the pack table of section 12.2. There is one pack per kind
/// (domain rule 3). The derived columns are stored as the table gives them; a
/// test of package 4 checks them against their formulas (section 12.14).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PackRow {
    /// The kind of every unit in the pack.
    pub kind: UnitKind,
    /// Rows of units when not rotated.
    pub rows: u32,
    /// Columns of units when not rotated.
    pub columns: u32,
    /// Units in the pack: rows x columns (domain rule 4).
    pub size: u32,
    /// Cost in gold.
    pub cost: u32,
    /// Tier, 1 to 3: cost / 100 (domain rule 5).
    pub tier: u32,
    /// Unit value: cost / size, rounded down (domain rule 6). It is the LP a
    /// surviving unit costs the loser (R8.16).
    pub unit_value: u32,
    /// Centre-to-centre distance between neighbouring units: 2.5 x radius.
    pub spacing: Fx,
    /// Width of the pack's box when not rotated.
    pub width: Fx,
    /// Height of the pack's box when not rotated.
    pub height: Fx,
}

/// The pack of `kind`.
pub fn pack(kind: UnitKind) -> &'static PackRow {
    todo!()
}

/// Every pack in the order of the table of section 12.2 (Chaff first), which
/// is the order of the shop.
pub fn packs() -> &'static [PackRow; UnitKind::COUNT] {
    todo!()
}
