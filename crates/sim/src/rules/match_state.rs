//! The match state (SPECS.md rule R8.17).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 15 fills them"
)]

use crate::data::{LayoutId, Tech, UnitKind, WallLayoutId};
use crate::num::{PackId, Slot, TeamId, UnitId, Vec2};

/// R8.17: what the rules of sections 8.9 and 8.11 read and change. `session`
/// keeps it. All of it follows from the match's inputs (the lobby settings,
/// the ban lists and the plans), which is why a match file can reproduce it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MatchState {
    /// The layout.
    pub layout: LayoutId,
    /// The wall layout in use, or [`WallLayoutId::NONE`].
    pub wall_layout: WallLayoutId,
    /// The banned kinds, in ascending order, each once (R8.29).
    pub banned: Vec<UnitKind>,
    /// The round number: 0 before the first build phase, then 1, 2, ...
    pub round: u32,
    /// The players, in slot order: one per seat of the layout.
    pub players: Vec<PlayerState>,
    /// Each placed pack's statistics totals, in ascending pack ID order
    /// (R8.16, UN15).
    pub pack_totals: Vec<PackTotals>,
}

/// One player's part of the match state (R8.17).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerState {
    /// The player's slot.
    pub slot: Slot,
    /// The player's team.
    pub team: TeamId,
    /// Life points; a whole number that may go below 0.
    pub lp: i32,
    /// Gold; never negative (domain rule 12).
    pub gold: u32,
    /// Whether the player is out (R8.30).
    pub out: bool,
    /// The placed packs, in purchase order.
    pub packs: Vec<PlacedPack>,
    /// The techs owned, in purchase order; filtered by kind, this is the
    /// order R8.1 applies them in.
    pub techs: Vec<OwnedTech>,
    /// The next free unit counter: 1 at the start of the match; after a pack,
    /// that pack's counter + its size (R8.22).
    pub next_unit_counter: u32,
}

/// A pack a player has placed (R8.17). It takes part in every later battle
/// and cannot be changed once its round's battle has started (R8.27).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlacedPack {
    /// The kind of its units.
    pub kind: UnitKind,
    /// The centre of the pack.
    pub centre: Vec2,
    /// Whether it is rotated: rows and columns swapped (R8.23).
    pub rotated: bool,
    /// The ID of its first unit, which is also the pack's ID (R6.20).
    pub first_unit_id: UnitId,
    /// The round it was bought in.
    pub round: u32,
}

/// A tech a player owns for one kind (domain rule 7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OwnedTech {
    /// The kind it was bought for.
    pub kind: UnitKind,
    /// The tech.
    pub tech: Tech,
}

/// The statistics of one pack (UN15): its units' totals, spawned units
/// counting towards the pack of the Chaff that spawned them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PackTotals {
    /// The pack.
    pub pack: PackId,
    /// The totals of the last round that counted.
    pub last_round: StatTotals,
    /// The totals of the whole match.
    pub whole_match: StatTotals,
}

/// Summed unit statistics (R8.16).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StatTotals {
    /// Damage dealt, as a raw `Fx` sum.
    pub damage_dealt: i64,
    /// Damage soaked, as a raw `Fx` sum.
    pub damage_soaked: i64,
    /// Kills.
    pub kills: u32,
}

/// R8.20: the match state at `Start`: one player per seat of `layout`, each
/// with the starting life points, no gold, no packs, no techs and unit
/// counter 1; nothing banned; round 0.
pub fn new_match(layout: LayoutId, wall_layout: WallLayoutId) -> MatchState {
    todo!()
}

impl MatchState {
    /// The player in `slot`.
    pub fn player(&self, slot: Slot) -> Option<&PlayerState> {
        todo!()
    }

    /// The player in `slot`, for changing.
    pub fn player_mut(&mut self, slot: Slot) -> Option<&mut PlayerState> {
        todo!()
    }
}
