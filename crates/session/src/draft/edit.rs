//! The edits of a draft plan and the reasons one is refused (SPECS.md rule
//! R8.25 and section 10.5).
//!
//! Plain data: this file has no behaviour.

use sim::{PackId, PlacementFault, Tech, TechFault, UnitKind, Vec2};

/// One edit of the draft plan (R8.25). The draft plan must be valid after
/// every edit, so an edit that would make it invalid is refused.
///
/// A pack is named by its ID, which is its `first_unit_id` in the plan
/// (R6.20). An edit that names packs may name any pack on the field: it acts
/// on those that are the local player's own packs of this round and leaves
/// any other alone (section 10.5).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum DraftEdit {
    /// Buys a pack and places it: appends it to the plan with the next free
    /// counter value as its ID.
    Buy {
        /// The kind.
        kind: UnitKind,
        /// Where the player wants its centre, in whole world units. The pack
        /// lands there moved the least distance that puts its box inside the
        /// deploy zone (section 10.5, "Place").
        centre: Vec2,
        /// Whether it is rotated.
        rotated: bool,
    },
    /// Moves packs by the same offset. All of them move, or none (section
    /// 10.5). One move is one step of the undo history, however many packs
    /// it moves. A drag with the mouse sends one move, when the button is
    /// released; until then the Build screen shows it as a preview.
    Move {
        /// The packs.
        packs: Vec<PackId>,
        /// The offset, in whole world units.
        delta: Vec2,
    },
    /// Rotates each pack: it keeps its centre, moved the least distance
    /// needed to keep its box inside the deploy zone, and is refused if the
    /// result would overlap.
    Rotate {
        /// The packs.
        packs: Vec<PackId>,
    },
    /// Sells each pack bought this round and refunds its full cost. The
    /// counter values it used are not given out again; a sale cannot be
    /// undone and removes the pack's earlier steps from the undo history.
    Sell {
        /// The packs.
        packs: Vec<PackId>,
    },
    /// Buys a tech for a kind (R8.22, step 4).
    BuyTech {
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
    },
    /// Reverts the most recent buy, move, rotation or tech purchase of this
    /// round.
    Undo,
}

/// Why the draft plan refused an edit. Section 10.5 gives the words the
/// Build screen shows for each.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EditRefusal {
    /// "Not enough gold" (R8.22, step 5).
    NotEnoughGold,
    /// "3 packs already bought this round" (R8.22, step 1).
    PackLimit,
    /// The kind is banned in this match (R8.29); it is absent from the shop.
    KindBanned,
    /// The placement is not valid (R8.24): "Overlaps another pack", "Too
    /// close to a wall", or, for a move of placed packs only, "Outside your
    /// deploy zone".
    Placement(PlacementFault),
    /// The tech cannot be bought (R8.22, step 4): "You need a pack of this
    /// kind"; already owned, which the card shows as "Owned"; or not a tech
    /// of that kind.
    Tech(TechFault),
    /// "A tech bought this round needs this pack": the sale would leave such
    /// a tech without a pack of its kind.
    TechNeedsPack,
    /// Undo with no step to revert.
    NothingToUndo,
    /// None of the named packs is an own pack of this round, so there is
    /// nothing to change (R8.27).
    NoOwnPack,
}

/// Where a pack would land if it were bought now (section 10.5, "Place"):
/// what the placement ghost shows.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Landing {
    /// The centre the pack would get: the wanted point moved the least
    /// distance that puts the box inside the deploy zone.
    pub centre: Vec2,
    /// Why it cannot be placed there, if it cannot: the ghost then carries a
    /// cross and the reason.
    pub fault: Option<PlacementFault>,
}
