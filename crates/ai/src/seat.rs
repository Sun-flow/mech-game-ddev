//! What one seat may know of the match, for the AI that plays it.
//!
//! [`plan_round`](crate::plan_round) is handed the match state and makes a
//! [`SeatView`] of it at once; nothing below it sees the state itself. The
//! view gives the seat's own player, the facts every player knows (its
//! arena, the round, the bans, the host's settings, the round's offer of
//! cards), and the rules of `sim` that check something of this seat against
//! the match. It gives nothing of another player: what the AI reads of its
//! opponent is the [`Opponent`](crate::Opponent) of R19.5, which only
//! [`Opponent::of_round`](crate::Opponent::of_round) makes.

use sim::data::{SeatRow, layout};
use sim::rules::{
    GivenDrop, MatchRules, MatchState, Offer, OfferedCard, PlacementFault, PlannedPack,
    PlayerState, RoundPlan, can_take, check_placement, drops_given, is_banned, own_pack_boxes,
    packs_per_round, player_for_plan,
};
use sim::{Fx, Rect, Slot, UnitKind, Vec2};

/// The match as the seat in one slot may know it. A copy is two words.
#[derive(Clone, Copy, Debug)]
pub struct SeatView<'a> {
    /// The match state: read here only.
    state: &'a MatchState,
    /// The seat's slot.
    slot: Slot,
}

impl<'a> SeatView<'a> {
    /// The view of `state` for the seat in `slot`.
    pub fn of(state: &'a MatchState, slot: Slot) -> SeatView<'a> {
        SeatView { state, slot }
    }

    /// The seat's slot.
    pub fn slot(&self) -> Slot {
        self.slot
    }

    /// The seat's own player, as the match state has them; `None` for a
    /// slot without a player.
    pub fn player(&self) -> Option<&'a PlayerState> {
        self.state.player(self.slot)
    }

    /// The round the match is in.
    pub fn round(&self) -> u32 {
        self.state.round
    }

    /// The seat's row of the match's layout: its deploy zone and where it
    /// stands (section 12.5); `None` for a slot the layout has no seat for.
    pub fn seat_row(&self) -> Option<&'static SeatRow> {
        layout(self.state.layout).seat(self.slot)
    }

    /// The width and the height of the match's arena (section 12.5).
    pub fn arena(&self) -> (Fx, Fx) {
        let row = layout(self.state.layout);
        (row.arena_width, row.arena_height)
    }

    /// The numbers of the match the host set (section 4.4).
    pub fn rules(&self) -> &'a MatchRules {
        &self.state.rules
    }

    /// R20.4: the round's offer of reinforcement cards, the same for every
    /// player; `None` in a round with none.
    pub fn offer(&self) -> Option<&'a Offer> {
        self.state.offer.as_ref()
    }

    /// Whether `kind` is banned for the match.
    pub fn is_banned(&self, kind: UnitKind) -> bool {
        is_banned(self.state, kind)
    }

    /// R20.3: whether the rules let `player`, the seat's player as a plan
    /// in the making has them, take `offered`.
    pub fn can_take(&self, player: &PlayerState, offered: &OfferedCard) -> bool {
        can_take(self.state, player, offered)
    }

    /// R20.20: the packs `player` may buy this round.
    pub fn packs_per_round(&self, player: &PlayerState) -> u32 {
        packs_per_round(self.state, player)
    }

    /// The drops the cards of `player` give this round, with `bought`
    /// bought before them.
    pub fn drops_given(&self, player: &PlayerState, bought: &[PlannedPack]) -> Vec<GivenDrop> {
        drops_given(self.state, player, bought)
    }

    /// Step 0 of R8.22: the seat's player as the card of `plan` leaves
    /// them; `None` for a plan whose card the rules refuse.
    pub fn player_for_plan(&self, plan: &RoundPlan) -> Option<PlayerState> {
        player_for_plan(self.state, self.slot, plan).ok()
    }

    /// R8.24: whether a pack of `kind` may stand at `centre`, beside the
    /// seat's packs of earlier rounds and `earlier`, those of this round.
    pub fn check_placement(
        &self,
        earlier: &[PlannedPack],
        kind: UnitKind,
        centre: Vec2,
        rotated: bool,
    ) -> Result<(), PlacementFault> {
        check_placement(self.state, self.slot, earlier, kind, centre, rotated)
    }

    /// The boxes of the seat's own packs: those placed in earlier rounds
    /// and `earlier`, those of this round.
    pub fn own_pack_boxes(&self, earlier: &'a [PlannedPack]) -> impl Iterator<Item = Rect> + 'a {
        own_pack_boxes(self.state, self.slot, earlier)
    }
}
