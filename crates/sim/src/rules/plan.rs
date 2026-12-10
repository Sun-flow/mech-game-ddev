//! The round plan: validating, applying and placing (SPECS.md rules R8.21 to
//! R8.24).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 15 fills them"
)]

use super::MatchState;
use crate::data::UnitKind;
use crate::num::{Rect, Slot, UnitId, Vec2};

/// R8.21: what a player does in a build phase.
///
/// A plan arrives from the network as bytes and is not trusted: kinds and
/// techs are the plain numbers a message carries, and any value may be out of
/// range until [`validate_plan`] has accepted the plan (R7.11).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct RoundPlan {
    /// The packs bought this round, in purchase order.
    pub packs: Vec<PlannedPack>,
    /// The techs bought this round, in purchase order.
    pub techs: Vec<PlannedTech>,
}

/// One pack of a round plan (R8.21).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlannedPack {
    /// The kind's number, 0 to 12 when valid.
    pub kind: u8,
    /// The centre of the pack.
    pub centre: Vec2,
    /// Whether it is rotated.
    pub rotated: bool,
    /// The ID of its first unit, chosen by the owning client (R8.25, TC10).
    pub first_unit_id: UnitId,
}

/// One tech purchase of a round plan (R8.21).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlannedTech {
    /// The number of the kind it is bought for, 0 to 12 when valid.
    pub kind: u8,
    /// The tech's number from section 12.3, 1 to 31 when valid.
    pub tech: u8,
}

/// Why a plan was rejected: the first failure of R8.22, with the index of the
/// failing entry.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlanError {
    /// What failed.
    pub fault: PlanFault,
    /// The index of the failing entry in `packs` or `techs` (or in the ban
    /// list), or `None` when the failure is not about one entry.
    pub index: Option<u32>,
}

/// The checks of R8.22 and R8.29, in the order R8.22 makes them. The event
/// log names them `pack_count`, `kind`, `unit_id`, `placement`, `tech`,
/// `gold` and `ban_list` (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlanFault {
    /// R8.22 step 1: more than 3 packs.
    PackCount,
    /// R8.22 step 1: a kind that is not one of the 13, or is banned.
    Kind,
    /// R8.22 step 2: a first unit ID with the wrong slot or a counter outside
    /// its range.
    UnitId,
    /// R8.22 step 3: a placement that is not valid (R8.24).
    Placement(PlacementFault),
    /// R8.22 step 4: a tech that cannot be bought.
    Tech(TechFault),
    /// R8.22 step 5: the packs and techs cost more than the player's gold.
    Gold,
    /// R8.29: a ban list with more than 2 entries, a repeated kind or an
    /// unknown kind.
    BanList,
}

/// Why a placement is not valid (R8.24). The build screen says which
/// (section 10.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlacementFault {
    /// The pack's box does not lie wholly inside the owner's deploy zone.
    OutsideDeployZone,
    /// The pack's box overlaps the box of another pack of the same owner.
    OverlapsPack,
    /// The pack's box overlaps a wall's blocked rectangle (R8.2).
    OverlapsWall,
}

/// Why a tech cannot be bought (R8.22 step 4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TechFault {
    /// The tech number is unknown, or the tech does not apply to that kind.
    NotForKind,
    /// The player already owns it for that kind.
    AlreadyOwned,
    /// The player has no placed pack of that kind, in this plan or earlier.
    NoPackOfKind,
}

/// R8.22: checks the plan of the player in `slot` against the match state,
/// in the order of the rule, and rejects it at the first failure. On success
/// it returns the player's gold after the round. An empty plan is valid. The
/// state is not changed.
pub fn validate_plan(state: &MatchState, slot: Slot, plan: &RoundPlan) -> Result<u32, PlanError> {
    todo!()
}

/// R8.22: validates the plan as [`validate_plan`] does and, if it is valid,
/// applies it: the packs are placed with the current round number, the techs
/// are owned, the gold is spent and the unit counter moves on. Returns the
/// player's gold after the round. On failure the state is not changed.
pub fn apply_plan(state: &mut MatchState, slot: Slot, plan: &RoundPlan) -> Result<u32, PlanError> {
    todo!()
}

/// R8.24: the box of a pack: the rectangle centred on `centre` with the width
/// and height of section 12.2, swapped when rotated.
pub fn pack_box(kind: UnitKind, centre: Vec2, rotated: bool) -> Rect {
    todo!()
}

/// R8.24: whether two rectangles overlap: their interiors intersect; touching
/// edges do not overlap.
pub fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    todo!()
}

/// R8.24: whether the player in `slot` may place a pack of `kind` at
/// `centre`: against the deploy zone, the walls' blocked rectangles, the
/// player's packs from earlier rounds, and `earlier`, the packs already in
/// this round's plan.
pub fn check_placement(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
) -> Result<(), PlacementFault> {
    todo!()
}
