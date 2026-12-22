//! The edits of a draft plan and the reasons one is refused (SPECS.md rule
//! R8.25 and section 10.5).
//!
//! Plain data: this file has no behaviour.

use sim::{LevelFault, PackId, PlacementFault, Tech, TechFault, UnitKind, Vec2};

/// One edit of the draft plan (R8.25). The draft plan must be valid after
/// every edit, so an edit that would make it invalid is refused. In play
/// only a buy, a tech purchase, a level, a move and a rotation can be
/// refused; a sale of an own pack of this round, the sale of a tech or the
/// taking back of a level bought this build phase, and an Undo with a step
/// to revert never are.
///
/// A pack is named by its ID, which is its `first_unit_id` in the plan
/// (R6.20). An edit that names packs may name any pack on the field: it acts
/// on those that are the local player's own packs of this round and leaves
/// any other alone (section 10.5).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum DraftEdit {
    /// Buys a pack: appends it to the plan with the next free counter value
    /// as its ID, and drops it into the deploy zone at the free spot nearest
    /// the zone's centre (R8.25, Q147), lying across its owner's screen
    /// (section 10.5, A90). The new pack is the last of the plan's packs.
    Buy {
        /// The kind.
        kind: UnitKind,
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
    /// counter values it used are not given out again. The player keeps
    /// every tech, also when a pack sold was the last of its kind (Q151).
    /// One sale is one step of the undo history, however many packs it
    /// sells; undone, each pack is back where it stood, with its ID and its
    /// place in the purchase order, and its cost is taken again.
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
    /// Buys a level for a pack placed in an earlier round (R17.10): the
    /// pack must be able to level, counting the levels already bought for
    /// it in this plan, and the level costs the pack's cost.
    BuyLevel {
        /// The pack.
        pack: PackId,
    },
    /// Sells a tech bought for a kind in this build phase (R8.25, A195):
    /// the last entry of the plan's techs that names the kind and the tech
    /// leaves it, so for a tech with levels the highest level bought this
    /// build phase. The purchases that stay cost what R8.22 step 4 gives
    /// them without it, so the gold rises by the plan's cost before less
    /// its cost after. A level owned from an earlier round is never sold:
    /// with no such entry the edit is refused with
    /// [`EditRefusal::NothingToSell`]. Undone, the entry is back at its
    /// place in the order, with the costs as they were.
    SellTech {
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
    },
    /// Takes back a level bought for a pack in this build phase (R8.25,
    /// Q428): the last entry of the plan's levels that names the pack
    /// leaves it, and the pack's cost comes back. With no such entry the
    /// edit is refused with [`EditRefusal::NothingToSell`]. Undone, the
    /// entry is back at its place in the order.
    TakeBackLevel {
        /// The pack.
        pack: PackId,
    },
    /// R20.8: takes the card at `position` of the round's offer, 1 to 4,
    /// with the choice it asks for, in place of whatever the draft held: a
    /// skip or another card. "A card that asks for a choice enters the
    /// draft only when its choice is complete", so the edit carries the
    /// whole choice; a value the card does not ask for must be `None`.
    TakeCard {
        /// The card's position in the offer, 1 to 4.
        position: u8,
        /// The kind chosen, for a card that asks for one.
        kind: Option<UnitKind>,
        /// The tech chosen, for a card that asks for one.
        tech: Option<Tech>,
        /// The pack chosen, for a card that asks for one.
        pack: Option<PackId>,
    },
    /// R20.8: marks Skip, dropping the card the draft holds. From then on
    /// the draft counts the skip's 50 gold (A223).
    SkipCard,
    /// R20.8: drops the card the draft holds, or unmarks Skip, which leaves
    /// nothing chosen. Unmarking Skip gives its 50 gold up, so it is refused
    /// with [`EditRefusal::NotEnoughGold`] once they are spent.
    ClearCard,
    /// Reverts the most recent edit of this build phase that has not been
    /// undone, whatever it was: a buy, a move, a rotation, a sale of a
    /// pack, a tech purchase, a level, the sale of a tech or a level taken
    /// back. Each Undo returns the plan to the state it was in before
    /// that edit, so it is never refused while a step is left; it reaches
    /// back to the first edit of the build phase and never into an earlier
    /// one (Q143). The counter values of an undone buy are not given out
    /// again.
    Undo,
}

/// Why the draft plan refused an edit. Section 10.5 gives the words the
/// Build screen shows for those it says in words; a move or rotation onto a
/// spot that is not valid is shown by the warning colour and a cross,
/// without a sentence.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EditRefusal {
    /// "Not enough gold" (R8.22, step 5).
    NotEnoughGold,
    /// "3 packs already bought this round" (R8.22, step 1). A buy for which
    /// the unit counters of bought packs are used up (R6.19), which no
    /// match reaches, is refused the same way (R8.25).
    PackLimit,
    /// The kind is banned in this match (R8.29); it is absent from the shop.
    KindBanned,
    /// "No room in the deploy zone" (R8.25): there is no spot in the deploy
    /// zone at which a pack of the kind bought would be validly placed.
    NoRoom,
    /// A move or rotation is not valid (R8.24): a pack would overlap another
    /// pack or a wall's blocked rectangle, or, for a move, leave the deploy
    /// zone. The screen shows no sentence for any of them: the packs being
    /// dragged are drawn in the warning colour and carry a cross (section
    /// 10.5). Which fault it is stays here for the rules and the tests. A
    /// buy is never refused with it: a pack that has no valid spot is
    /// refused with [`EditRefusal::NoRoom`].
    Placement(PlacementFault),
    /// The tech cannot be bought (R8.22, step 4): it is already owned, which
    /// the card shows as "Owned", or it is not a tech of that kind. The
    /// screen offers neither.
    Tech(TechFault),
    /// The level cannot be bought (R17.10): the pack has not the
    /// experience, "Not enough XP", or it is no pack of an earlier round of
    /// the player's, for which the screen offers no level.
    Level(LevelFault),
    /// The sale of a tech or the taking back of a level for which the plan
    /// holds no purchase of this build phase: there is nothing to sell, and
    /// the plan is unchanged (R8.25). The screen says nothing.
    NothingToSell,
    /// R20.8, R20.10 step 0a: the card cannot be taken: the round has no
    /// offer or no such card, a player may not take it, or its choice is
    /// not one it accepts. Also what a plan's `drops`, `moves`, `sells` or
    /// `beacon` is refused with, which no edit fills until packages 66 and
    /// 69 build theirs.
    Card,
    /// R20.8: Skip is marked already, or nothing is chosen that could be
    /// dropped: the edit would change nothing.
    NoCardTaken,
    /// Undo with no step to revert: no edit of this build phase is left to
    /// undo. The screen disables Undo then; an Undo is never refused
    /// otherwise.
    NothingToUndo,
    /// None of the named packs is an own pack of this round, so there is
    /// nothing to change (R8.27).
    NoOwnPack,
}
