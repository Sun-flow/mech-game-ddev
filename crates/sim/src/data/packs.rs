//! The pack table (SPECS.md section 12.2).

use super::{UnitKind, rule_constants};
use crate::num::Fx;

/// One row of the pack table of section 12.2. There is one pack per kind
/// that can be bought (domain rule 3); the Thrall, a spawned kind, has none. The derived columns are stored as the table gives them; a
/// test checks them against their formulas (section 12.14).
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

impl PackRow {
    /// R8.24: the width and height of the pack's box as it lies: swapped
    /// when the pack is rotated. The box of a pack is made from it.
    pub fn extent(&self, rotated: bool) -> (Fx, Fx) {
        if rotated {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }

    /// R8.23: the rows and columns of units as the pack lies: swapped when
    /// the pack is rotated. The positions of a pack's units are made from
    /// it.
    pub fn grid(&self, rotated: bool) -> (u32, u32) {
        if rotated {
            (self.columns, self.rows)
        } else {
            (self.rows, self.columns)
        }
    }
}

/// The pack of `kind`, a kind that can be bought. The Thrall has no pack
/// (R21.13): a rule that reads a tier or a unit value for a unit of any
/// kind asks [`tier_of`] or [`unit_value_of`], and nothing asks here for a
/// Thrall, which would be given the first row.
pub fn pack(kind: UnitKind) -> &'static PackRow {
    PACKS
        .iter()
        .find(|row| row.kind == kind)
        .unwrap_or(&PACKS[0])
}

/// The tier a rule reads for a unit of `kind`: its pack's (section 12.2),
/// and 1 for a Thrall (R21.13). Scavenge counts its Chaff by it (R8.10).
pub fn tier_of(kind: UnitKind) -> u32 {
    if kind.is_spawned_kind() {
        rule_constants().thrall_tier
    } else {
        pack(kind).tier
    }
}

/// The unit value a rule reads for a unit of `kind`: its pack's (section
/// 12.2), and 15 for a Thrall (R21.13). The round result and a
/// free-for-all's points sum it (R8.16, R16.3).
pub fn unit_value_of(kind: UnitKind) -> u32 {
    if kind.is_spawned_kind() {
        rule_constants().thrall_unit_value
    } else {
        pack(kind).unit_value
    }
}

/// Every pack in the order of the table of section 12.2 (Chaff first), which
/// is the order of the shop.
pub fn packs() -> &'static [PackRow; UnitKind::COUNT] {
    &PACKS
}

/// The table of section 12.2, in its order. Spacing, width and height are
/// written as tenths of an arena unit.
static PACKS: [PackRow; UnitKind::COUNT] = [
    PackRow {
        kind: UnitKind::Chaff,
        rows: 3,
        columns: 6,
        size: 18,
        cost: 100,
        tier: 1,
        unit_value: 5,
        spacing: Fx::from_decimal(125, 10),
        width: Fx::from_decimal(725, 10),
        height: Fx::from_decimal(350, 10),
    },
    PackRow {
        kind: UnitKind::Skirmisher,
        rows: 3,
        columns: 4,
        size: 12,
        cost: 100,
        tier: 1,
        unit_value: 8,
        spacing: Fx::from_decimal(125, 10),
        width: Fx::from_decimal(475, 10),
        height: Fx::from_decimal(350, 10),
    },
    PackRow {
        kind: UnitKind::Scout,
        rows: 2,
        columns: 3,
        size: 6,
        cost: 100,
        tier: 1,
        unit_value: 16,
        spacing: Fx::from_decimal(200, 10),
        width: Fx::from_decimal(560, 10),
        height: Fx::from_decimal(360, 10),
    },
    PackRow {
        kind: UnitKind::Sniper,
        rows: 1,
        columns: 1,
        size: 1,
        cost: 100,
        tier: 1,
        unit_value: 100,
        spacing: Fx::from_decimal(250, 10),
        width: Fx::from_decimal(200, 10),
        height: Fx::from_decimal(200, 10),
    },
    PackRow {
        kind: UnitKind::Striker,
        rows: 1,
        columns: 3,
        size: 3,
        cost: 200,
        tier: 2,
        unit_value: 66,
        spacing: Fx::from_decimal(250, 10),
        width: Fx::from_decimal(700, 10),
        height: Fx::from_decimal(200, 10),
    },
    PackRow {
        kind: UnitKind::Bruiser,
        rows: 1,
        columns: 2,
        size: 2,
        cost: 200,
        tier: 2,
        unit_value: 100,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(675, 10),
        height: Fx::from_decimal(300, 10),
    },
    PackRow {
        kind: UnitKind::Sentinel,
        rows: 1,
        columns: 2,
        size: 2,
        cost: 200,
        tier: 2,
        unit_value: 100,
        spacing: Fx::from_decimal(500, 10),
        width: Fx::from_decimal(900, 10),
        height: Fx::from_decimal(400, 10),
    },
    PackRow {
        kind: UnitKind::Ranger,
        rows: 1,
        columns: 3,
        size: 3,
        cost: 200,
        tier: 2,
        unit_value: 66,
        spacing: Fx::from_decimal(250, 10),
        width: Fx::from_decimal(700, 10),
        height: Fx::from_decimal(200, 10),
    },
    PackRow {
        kind: UnitKind::Dragoon,
        rows: 1,
        columns: 4,
        size: 4,
        cost: 200,
        tier: 2,
        unit_value: 50,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(1425, 10),
        height: Fx::from_decimal(300, 10),
    },
    PackRow {
        kind: UnitKind::Berserker,
        rows: 1,
        columns: 3,
        size: 3,
        cost: 200,
        tier: 2,
        unit_value: 66,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(1050, 10),
        height: Fx::from_decimal(300, 10),
    },
    PackRow {
        kind: UnitKind::Interceptor,
        rows: 1,
        columns: 3,
        size: 3,
        cost: 200,
        tier: 2,
        unit_value: 66,
        spacing: Fx::from_decimal(250, 10),
        width: Fx::from_decimal(700, 10),
        height: Fx::from_decimal(200, 10),
    },
    PackRow {
        kind: UnitKind::Echo,
        rows: 1,
        columns: 1,
        size: 1,
        cost: 200,
        tier: 2,
        unit_value: 200,
        spacing: Fx::from_decimal(300, 10),
        width: Fx::from_decimal(240, 10),
        height: Fx::from_decimal(240, 10),
    },
    PackRow {
        kind: UnitKind::Seeder,
        rows: 1,
        columns: 2,
        size: 2,
        cost: 200,
        tier: 2,
        unit_value: 100,
        spacing: Fx::from_decimal(300, 10),
        width: Fx::from_decimal(540, 10),
        height: Fx::from_decimal(240, 10),
    },
    PackRow {
        kind: UnitKind::Artillery,
        rows: 1,
        columns: 2,
        size: 2,
        cost: 300,
        tier: 3,
        unit_value: 150,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(675, 10),
        height: Fx::from_decimal(300, 10),
    },
    PackRow {
        kind: UnitKind::Shield,
        rows: 1,
        columns: 2,
        size: 2,
        cost: 300,
        tier: 3,
        unit_value: 150,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(675, 10),
        height: Fx::from_decimal(300, 10),
    },
    PackRow {
        kind: UnitKind::Summoner,
        rows: 1,
        columns: 1,
        size: 1,
        cost: 300,
        tier: 3,
        unit_value: 300,
        spacing: Fx::from_decimal(375, 10),
        width: Fx::from_decimal(300, 10),
        height: Fx::from_decimal(300, 10),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::unit_stats;

    /// One row of section 12.2, typed again; spacing, width and height in
    /// tenths of an arena unit.
    struct Expected {
        kind: UnitKind,
        rows: u32,
        columns: u32,
        size: u32,
        cost: u32,
        tier: u32,
        unit_value: u32,
        spacing_tenths: i64,
        width_tenths: i64,
        height_tenths: i64,
    }

    #[rustfmt::skip]
    fn section_12_2() -> [Expected; 16] {
        let row = |kind, rows, columns, size, cost, tier, unit_value, spacing_tenths, width_tenths, height_tenths| Expected {
            kind, rows, columns, size, cost, tier, unit_value, spacing_tenths, width_tenths, height_tenths,
        };
        [
            row(UnitKind::Chaff, 3, 6, 18, 100, 1, 5, 125, 725, 350),
            row(UnitKind::Skirmisher, 3, 4, 12, 100, 1, 8, 125, 475, 350),
            row(UnitKind::Scout, 2, 3, 6, 100, 1, 16, 200, 560, 360),
            row(UnitKind::Sniper, 1, 1, 1, 100, 1, 100, 250, 200, 200),
            row(UnitKind::Striker, 1, 3, 3, 200, 2, 66, 250, 700, 200),
            row(UnitKind::Bruiser, 1, 2, 2, 200, 2, 100, 375, 675, 300),
            row(UnitKind::Sentinel, 1, 2, 2, 200, 2, 100, 500, 900, 400),
            row(UnitKind::Ranger, 1, 3, 3, 200, 2, 66, 250, 700, 200),
            row(UnitKind::Dragoon, 1, 4, 4, 200, 2, 50, 375, 1425, 300),
            row(UnitKind::Berserker, 1, 3, 3, 200, 2, 66, 375, 1050, 300),
            row(UnitKind::Interceptor, 1, 3, 3, 200, 2, 66, 250, 700, 200),
            row(UnitKind::Echo, 1, 1, 1, 200, 2, 200, 300, 240, 240),
            row(UnitKind::Seeder, 1, 2, 2, 200, 2, 100, 300, 540, 240),
            row(UnitKind::Artillery, 1, 2, 2, 300, 3, 150, 375, 675, 300),
            row(UnitKind::Shield, 1, 2, 2, 300, 3, 150, 375, 675, 300),
            row(UnitKind::Summoner, 1, 1, 1, 300, 3, 300, 375, 300, 300),
        ]
    }

    #[test]
    fn every_row_matches_section_12_2_in_table_order() {
        let table = packs();
        for (index, expected) in section_12_2().into_iter().enumerate() {
            let row = &table[index];
            let kind = expected.kind;
            assert_eq!(row.kind, kind, "row {index}");
            assert_eq!(row.rows, expected.rows, "{kind:?} rows");
            assert_eq!(row.columns, expected.columns, "{kind:?} columns");
            assert_eq!(row.size, expected.size, "{kind:?} size");
            assert_eq!(row.cost, expected.cost, "{kind:?} cost");
            assert_eq!(row.tier, expected.tier, "{kind:?} tier");
            assert_eq!(row.unit_value, expected.unit_value, "{kind:?} value");
            assert_eq!(
                row.spacing,
                Fx::from_decimal(expected.spacing_tenths, 10),
                "{kind:?} spacing"
            );
            assert_eq!(
                row.width,
                Fx::from_decimal(expected.width_tenths, 10),
                "{kind:?} width"
            );
            assert_eq!(
                row.height,
                Fx::from_decimal(expected.height_tenths, 10),
                "{kind:?} height"
            );
        }
    }

    #[test]
    fn there_is_one_pack_per_kind_and_pack_finds_it() {
        for kind in UnitKind::ALL {
            let matching = packs().iter().filter(|row| row.kind == kind).count();
            assert_eq!(matching, 1, "{kind:?}");
            assert_eq!(pack(kind).kind, kind);
            assert!(std::ptr::eq(
                pack(kind),
                packs().iter().find(|row| row.kind == kind).unwrap()
            ));
        }
    }

    #[test]
    fn derived_columns_follow_their_formulas() {
        for row in packs() {
            let kind = row.kind;
            let radius = unit_stats(kind).radius;
            assert_eq!(row.size, row.rows * row.columns, "{kind:?} size");
            assert_eq!(row.tier, row.cost / 100, "{kind:?} tier");
            assert!((1..=3).contains(&row.tier), "{kind:?} tier range");
            assert_eq!(row.unit_value, row.cost / row.size, "{kind:?} value");
            assert_eq!(row.spacing, radius.ratio(5, 2), "{kind:?} spacing");

            let across = |count: u32| {
                row.spacing * Fx::from_int(i32::try_from(count - 1).unwrap())
                    + radius * Fx::from_int(2)
            };
            assert_eq!(row.width, across(row.columns), "{kind:?} width");
            assert_eq!(row.height, across(row.rows), "{kind:?} height");
        }
    }
}
