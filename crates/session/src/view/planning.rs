//! The board as the local player is planning it (SPECS.md sections 10.5,
//! 16.8 and 20.10): worked out once by the session when the match state or
//! the draft changes, and read by the Build screen, by `game` and through it
//! by the renderer, so that none of them works it out again each frame.

use std::borrow::Cow;
use std::cell::OnceCell;

use protocol::event::PairingBoard;
use sim::data::layout;
use sim::rules::{PlacedPack, player_after_plan, player_for_plan};
use sim::{
    FirstTarget, MatchState, PackId, PlayerState, RoundPlan, Slot, UnitKind, Vec2, first_targets,
    first_targets_on_board,
};

use super::{BuildView, MatchView, own_pair};
use crate::match_flow::half_turned;
use crate::match_flow::is_round_robin;

/// Section 16.8: the local player's board of a round robin, as the Build
/// screen's field shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlanningPair {
    /// The player the local player faces, or whose copy they face.
    pub opponent: Slot,
    /// Whether the local player sits in board seat 1, whose army the
    /// battle turns (R16.6).
    pub local_seat_1: bool,
}

/// Where a pack on the field comes from, which says what can be done to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PackOrigin {
    /// Placed in an earlier round, by any player.
    Earlier,
    /// Bought this round by the local player: it can be refunded.
    Bought,
    /// Dropped this round for the local player (R20.14): it can be sold,
    /// not refunded.
    Dropped,
}

/// A pack on the field: the local player's as the draft plan leaves them,
/// the other players' as the match state has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FieldPack {
    /// Its ID: its first unit's ID (R6.20).
    pub id: PackId,
    /// Its owner.
    pub owner: Slot,
    /// Its kind.
    pub kind: UnitKind,
    /// Its centre.
    pub centre: Vec2,
    /// Whether it is turned a quarter.
    pub rotated: bool,
    /// Where it comes from.
    pub origin: PackOrigin,
    /// Its level (R17.6), for an own pack with what this round's plan makes
    /// of it: the levels bought (Q139) and those the card taken gives.
    pub level: u32,
    /// Its experience, after the levels bought.
    pub xp: u32,
    /// The gold paid for it (R20.9), which selling it returns.
    pub paid: u32,
}

impl FieldPack {
    /// Whether it is a pack of this round.
    pub fn this_round(&self) -> bool {
        self.origin != PackOrigin::Earlier
    }
}

/// The board as the local player is planning it, for one match state, one
/// set of pairs and one draft plan. Two are equal when their board, pair
/// and player are: the first targets follow from those.
#[derive(Clone, Debug, Default)]
pub struct PlanningPicture {
    /// Section 16.8: in a round robin, the match state of the player's own
    /// board in their planning frame: the local player and the player they
    /// face, every pack of the other turned a half turn about the arena's
    /// centre, and no other player. An opponent who has gone out since the
    /// pairing has no units on the board (R16.6) and shows none; a copy of
    /// such a player is still their army. `None` in every other mode, whose
    /// field shows the match state itself.
    pub board: Option<MatchState>,
    /// The pair of that board; `None` in every other mode and for a player
    /// with no board this round.
    pub pair: Option<PlanningPair>,
    /// The local player as the whole draft leaves them (section 20.10, "The
    /// board as the draft leaves it"), or as the match state has them for a
    /// plan that is not valid, which no edit leaves (R8.25). `None` when
    /// they have no seat.
    pub after: Option<PlayerState>,
    /// The local player as step 0 of R8.22 leaves them for the draft: with
    /// the card taken, and the gold and packs of its sells and moves, before
    /// anything is bought. Prices and limits are asked of it. As the match
    /// state has them for a plan that is not valid; `None` when they have no
    /// seat.
    pub buyer: Option<PlayerState>,
    /// Every pack on the field, in the order `build.next_pack` steps
    /// through them: the local player's in purchase order, then the other
    /// players' by slot and purchase order (section 10.5). Another player's
    /// packs of this round are not in the match state, so they are not
    /// here. In a round robin the field is the player's own board.
    pub packs: Vec<FieldPack>,
    /// [`PlanningPicture::first_targets`], once something has asked for
    /// them. They take a battle to work out, and only the drawing of the
    /// world reads them: a match nobody watches never works them out.
    first_targets: OnceCell<Vec<FirstTarget>>,
}

impl PartialEq for PlanningPicture {
    fn eq(&self, other: &PlanningPicture) -> bool {
        /// What two pictures are compared by: everything but the first
        /// targets, which follow from the rest.
        fn parts(picture: &PlanningPicture) -> impl PartialEq + '_ {
            let PlanningPicture {
                board,
                pair,
                after,
                buyer,
                packs,
                first_targets: _,
            } = picture;
            (board, pair, after, buyer, packs)
        }
        parts(self) == parts(other)
    }
}

impl Eq for PlanningPicture {}

impl PlanningPicture {
    /// The picture for `state`, the round's `pairs` (empty in every mode
    /// but a round robin) and the local player's `plan`.
    pub fn of(
        state: &MatchState,
        local: Slot,
        pairs: &[PairingBoard],
        plan: &RoundPlan,
    ) -> PlanningPicture {
        let facing = own_pair(pairs, local).map(|pair| (pair, pair.opponent_of(local)));
        let round_robin = is_round_robin(state.layout);
        let board = round_robin.then(|| board_state(state, local, facing.map(|(_, of)| of)));
        let pair = facing
            .filter(|_| round_robin)
            .map(|(pair, (opponent, _))| PlanningPair {
                opponent,
                local_seat_1: pair.seat0 != local,
            });
        let after = player_after_plan(state, local, plan)
            .ok()
            .or_else(|| state.player(local).cloned());
        let buyer = player_for_plan(state, local, plan)
            .ok()
            .or_else(|| state.player(local).cloned());
        let packs = field_packs(board.as_ref().unwrap_or(state), local, after.as_ref(), plan);
        PlanningPicture {
            board,
            pair,
            after,
            buyer,
            packs,
            first_targets: OnceCell::new(),
        }
    }

    /// R17.16: the first targets of the units on the field with the draft
    /// applied, in ascending unit ID; on a round robin's board those of the
    /// board's battle (R16.6). `own` is the match state the picture was
    /// made for. Worked out when first asked for, and kept with the
    /// picture.
    pub fn first_targets(&self, own: &MatchState) -> &[FirstTarget] {
        self.first_targets
            .get_or_init(|| targets(self.shown(own), self.pair, self.after.as_ref()))
    }

    /// The match state the Build screen's field shows: the board of a round
    /// robin, or `own`, the match's own.
    pub fn shown<'a>(&'a self, own: &'a MatchState) -> &'a MatchState {
        self.board.as_ref().unwrap_or(own)
    }
}

impl<'a> MatchView<'a> {
    /// The planning picture of the build phase `build` of this match: the
    /// one the session keeps, or for a view made by hand without one (a
    /// test's), one worked out here.
    pub fn planning(&self, build: &BuildView<'a>) -> Cow<'a, PlanningPicture> {
        let (state, local, pairs) = (self.state, self.local_slot, self.pairs());
        match build.planning {
            Some(kept) => Cow::Borrowed(kept),
            None => Cow::Owned(PlanningPicture::of(state, local, pairs, build.plan)),
        }
    }
}

/// [`PlanningPicture::packs`]: the packs of `after`, the local player as the
/// draft `plan` leaves them, then those of the other players of `shown` by
/// slot.
fn field_packs(
    shown: &MatchState,
    local: Slot,
    after: Option<&PlayerState>,
    plan: &RoundPlan,
) -> Vec<FieldPack> {
    let mut others: Vec<&PlayerState> = shown
        .players
        .iter()
        .filter(|player| player.slot != local)
        .collect();
    others.sort_by_key(|player| player.slot);
    let own = |placed: &PlacedPack| {
        let id = placed.first_unit_id;
        if plan.packs.iter().any(|bought| bought.first_unit_id == id) {
            PackOrigin::Bought
        } else if plan.drops.iter().any(|drop| drop.pack.first_unit_id == id) {
            PackOrigin::Dropped
        } else {
            PackOrigin::Earlier
        }
    };
    after
        .into_iter()
        .chain(others)
        .flat_map(|player| {
            player.packs.iter().map(move |placed| FieldPack {
                id: PackId(placed.first_unit_id.0),
                owner: player.slot,
                kind: placed.kind,
                centre: placed.centre,
                rotated: placed.rotated,
                origin: if player.slot == local {
                    own(placed)
                } else {
                    PackOrigin::Earlier
                },
                level: placed.level,
                xp: placed.xp,
                paid: placed.paid,
            })
        })
        .collect()
}

/// [`PlanningPicture::board`] for `local`, who faces `facing`: the other
/// player and whether it is a copy of them.
fn board_state(state: &MatchState, local: Slot, facing: Option<(Slot, bool)>) -> MatchState {
    let row = layout(state.layout);
    let mut board = state.clone();
    board.players.retain_mut(|player| {
        if player.slot == local {
            return true;
        }
        let Some((other, copy)) = facing else {
            return false;
        };
        if player.slot != other {
            return false;
        }
        if player.out && !copy {
            player.packs.clear();
        }
        for pack in &mut player.packs {
            pack.centre = half_turned(row.arena_width, row.arena_height, pack.centre);
        }
        true
    });
    board
}

/// R17.16: the first targets on the field `shown` with the local player as
/// `after` has them. On a round robin's board the battle turns the units of
/// board seat 1, not their packs (R16.6): the opponent's packs go back
/// where their plan put them, and the opponent is in the battle even when
/// out (a copy).
fn targets(
    shown: &MatchState,
    pair: Option<PlanningPair>,
    after: Option<&PlayerState>,
) -> Vec<FirstTarget> {
    let mut state = shown.clone();
    if let Some(pair) = pair {
        let row = layout(state.layout);
        for player in &mut state.players {
            if player.slot == pair.opponent {
                player.out = false;
                for pack in &mut player.packs {
                    pack.centre = half_turned(row.arena_width, row.arena_height, pack.centre);
                }
            }
        }
    }
    let local = after.map(|after| after.slot);
    if let Some(after) = after
        && let Some(player) = state.players.iter_mut().find(|p| p.slot == after.slot)
    {
        player.clone_from(after);
    }
    match (pair, local) {
        (Some(pair), Some(local)) if pair.local_seat_1 => first_targets_on_board(&state, local),
        (Some(pair), _) => first_targets_on_board(&state, pair.opponent),
        (None, _) => first_targets(&state),
    }
}
