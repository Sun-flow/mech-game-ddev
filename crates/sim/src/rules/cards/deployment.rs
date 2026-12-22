//! Deployment cards (SPECS.md sections 8.9 and 20.8): what the cards of
//! this category need, accept and do when taken, and what holding them
//! allows: more packs per round (R20.20), and the plan's `moves` (R20.23),
//! `sells` (R20.24) and `beacon` (R20.25).

use super::{CardChoice, HeldCard, OfferedCard};
use crate::data::{Card, Wall, layout, rule_constants, wall_layout};
use crate::field::{blocked_rect, point_in_rect, segment_touches_rect};
use crate::num::{Fx, Rect, Vec2};
use crate::rules::plan::{
    BeaconFault, MoveFault, PlanError, PlanFault, PlannedBeacon, RoundPlan, SellFault,
    check_placement_with,
};
use crate::rules::{MatchState, PlacedPack, PlayerState};

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside. No card of the category needs anything.
pub(super) fn can_take(_state: &MatchState, _player: &PlayerState, _offered: &OfferedCard) -> bool {
    true
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player`. No card of
/// the category asks for one.
pub(super) fn accepts(
    _state: &MatchState,
    _player: &PlayerState,
    _offered: &OfferedCard,
    _choice: &CardChoice,
) -> bool {
    true
}

/// R20.10 step 0a: what `held`, a card of this category that `player`
/// has just taken, does at once; the steps of R8.22 that follow read the
/// player it leaves. No card of the category acts when taken: it is held,
/// and the functions below read it among the held cards.
pub(super) fn when_taken(
    _state: &MatchState,
    _player: &mut PlayerState,
    _held: &HeldCard,
    _choice: &CardChoice,
) {
}

/// How many `card` the player holds, and how many of those were taken this
/// round: what a card "held" gives and what one "taken this round" gives.
fn held_of(state: &MatchState, player: &PlayerState, card: Card) -> (u32, u32) {
    let held = player.cards.iter().filter(|held| held.card == card);
    held.fold((0, 0), |(all, this_round), held| {
        (all + 1, this_round + u32::from(held.round == state.round))
    })
}

/// R8.22 step 1 (R20.20): the packs `player` may buy this round: "the
/// match's, plus 1 for each Extra Deployment held, plus 2 for each Rapid
/// Deployment taken this round". `player` is the player as step 0 of
/// R8.22 leaves them, who holds the card the plan takes
/// ([`player_for_plan`](crate::rules::player_for_plan)).
pub fn packs_per_round(state: &MatchState, player: &PlayerState) -> u32 {
    let constants = rule_constants();
    let (extra, _) = held_of(state, player, Card::ExtraDeployment);
    let (_, rapid) = held_of(state, player, Card::RapidDeployment);
    state
        .rules
        .packs_per_round
        .saturating_add(constants.extra_deployment_packs.saturating_mul(extra))
        .saturating_add(constants.rapid_deployment_packs.saturating_mul(rapid))
}

/// R20.23: the packs of earlier rounds `player` may move this round: "with
/// Redeploy taken this round a plan's `moves` may hold up to 2 entries, and
/// with Mobile Command held 1 more". `player` is as for
/// [`packs_per_round`].
pub fn moves_per_round(state: &MatchState, player: &PlayerState) -> u32 {
    let constants = rule_constants();
    let (_, redeploy) = held_of(state, player, Card::Redeploy);
    let (command, _) = held_of(state, player, Card::MobileCommand);
    let from_redeploy = if redeploy > 0 {
        constants.redeploy_moves
    } else {
        0
    };
    let from_command = if command > 0 {
        constants.mobile_command_moves
    } else {
        0
    };
    from_redeploy + from_command
}

/// R20.24: the packs `player` may sell this round: "a player may sell 1
/// pack a round (Q452), and 2 more with Recycler held". The plan's `sells`
/// and its drops sold (R20.10) count against it together. It holds in
/// every round and with the cards off (P69.1). `player` is as for
/// [`packs_per_round`].
pub fn sells_per_round(state: &MatchState, player: &PlayerState) -> u32 {
    let constants = rule_constants();
    let (recycler, _) = held_of(state, player, Card::Recycler);
    if recycler > 0 {
        constants.sells_per_round + constants.recycler_sells
    } else {
        constants.sells_per_round
    }
}

/// R20.10 step 0b for `sells` (R20.24): each pack sold leaves `player`,
/// who gains its `paid` (R20.9). Returns the sells the player has left
/// this round, [`sells_per_round`] less the plan's `sells`, which the
/// drops sold count against (R20.10 steps 2 and 3).
///
/// `player` holds the packs of earlier rounds only, those of this round
/// being in the plan, so an entry that names no pack of theirs is one the
/// rule refuses. A plan of a hostile sender may hold any number of entries;
/// the walk ends at the first one past the sells there are.
pub(in crate::rules) fn check_sells(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
) -> Result<u32, PlanError> {
    let mut left = sells_per_round(state, player);
    for (index, &named) in plan.sells.iter().enumerate() {
        let refused = |fault| PlanError::at_entry(PlanFault::Sell(fault), index);
        left = left
            .checked_sub(1)
            .ok_or_else(|| refused(SellFault::NoneLeft))?;
        let place = player
            .pack_index(named)
            .ok_or_else(|| refused(SellFault::NoSuchPack))?;
        let sold = player.packs.remove(place);
        player.gold = player.gold.saturating_add(sold.paid);
    }
    Ok(left)
}

/// R20.10 step 0b for `moves` (R20.23): each pack moved has its new
/// centre and rotation in `player`, whom the placements of step 3 then
/// read. All of them are made first and then each is checked by R8.24
/// against the player's other packs "as they now stand, so two packs can
/// change places".
pub(in crate::rules) fn check_moves(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
) -> Result<(), PlanError> {
    let most = usize::try_from(moves_per_round(state, player)).unwrap_or(usize::MAX);
    for (index, wanted) in plan.moves.iter().enumerate() {
        let refused = |fault| PlanError::at_entry(PlanFault::Move(fault), index);
        if index >= most {
            return Err(refused(MoveFault::NoneLeft));
        }
        let place = player
            .pack_index(wanted.first_unit_id)
            .ok_or_else(|| refused(MoveFault::NoSuchPack))?;
        let before = plan.moves.get(..index).unwrap_or_default();
        if before
            .iter()
            .any(|earlier| earlier.first_unit_id == wanted.first_unit_id)
        {
            return Err(refused(MoveFault::MovedTwice));
        }
        if let Some(moved) = player.packs.get_mut(place) {
            moved.centre = wanted.centre;
            moved.rotated = wanted.rotated;
        }
    }
    for (index, wanted) in plan.moves.iter().enumerate() {
        let Some(moved) = player.placed_pack(wanted.first_unit_id) else {
            continue;
        };
        let others = player
            .packs
            .iter()
            .filter(|other| other.first_unit_id != moved.first_unit_id)
            .map(PlacedPack::pack_box);
        check_placement_with(
            state,
            player.slot,
            others,
            moved.kind,
            moved.centre,
            moved.rotated,
        )
        .map_err(|fault| {
            PlanError::at_entry(PlanFault::Move(MoveFault::Placement(fault)), index)
        })?;
    }
    Ok(())
}

/// R20.10 step 4b for `beacon` (R20.25): at most one, and one the player
/// may draw ([`may_place_beacon`]). Returns the beacon the match state
/// keeps for the round's battle.
pub(in crate::rules) fn check_beacon(
    state: &MatchState,
    player: &PlayerState,
    plan: &RoundPlan,
) -> Result<Option<PlannedBeacon>, PlanError> {
    let refused = |fault| PlanError::of_whole_plan(PlanFault::Beacon(fault));
    match plan.beacon.as_slice() {
        [] => Ok(None),
        [beacon] => match may_place_beacon(state, player, beacon) {
            Ok(()) => Ok(Some(*beacon)),
            Err(fault) => Err(refused(fault)),
        },
        _ => Err(refused(BeaconFault::TooMany)),
    }
}

/// R20.25: the rectangle of `wall` that a beacon's path may not touch: its
/// blocked rectangle (R8.2) "with xr and yb each raw 1 larger", its full
/// width. R8.2 leaves the far edges out, so a half turn would bring a path
/// along the right edge, which is clear, onto the left edge, which is not
/// (R16.6).
fn wall_for_a_path(wall: &Wall) -> Rect {
    let blocked = blocked_rect(wall);
    let raw_1 = Fx::from_raw(1);
    Rect {
        min: blocked.min,
        max: Vec2 {
            x: blocked.max.x + raw_1,
            y: blocked.max.y + raw_1,
        },
    }
}

/// R20.25: whether `player` may draw a beacon this round, wherever it
/// lies: "with Mobile Beacon taken this round, or Command Beacon held".
/// `player` is as for [`packs_per_round`].
pub fn has_beacon(state: &MatchState, player: &PlayerState) -> bool {
    let (_, mobile) = held_of(state, player, Card::MobileBeacon);
    let (command, _) = held_of(state, player, Card::CommandBeacon);
    mobile > 0 || command > 0
}

/// R20.25: whether `player` may draw `beacon`: they have one to draw
/// ([`has_beacon`]), its centre lies in their deploy zone, its bend and its
/// end lie in the arena, all three edges included, and neither leg of its
/// path touches a wall's blocked rectangle.
///
/// The points come from the network and can be any numbers; the legs are
/// looked at only once all three points are known to be in the arena.
pub fn may_place_beacon(
    state: &MatchState,
    player: &PlayerState,
    beacon: &PlannedBeacon,
) -> Result<(), BeaconFault> {
    if !has_beacon(state, player) {
        return Err(BeaconFault::NoCard);
    }
    let layout = layout(state.layout);
    let in_zone = layout
        .seat(player.slot)
        .is_some_and(|seat| point_in_rect(beacon.centre, &seat.deploy_zone));
    if !in_zone {
        return Err(BeaconFault::OutsideDeployZone);
    }
    let arena = Rect {
        min: Vec2::ZERO,
        max: Vec2 {
            x: layout.arena_width,
            y: layout.arena_height,
        },
    };
    if !point_in_rect(beacon.bend, &arena) || !point_in_rect(beacon.end, &arena) {
        return Err(BeaconFault::OutsideArena);
    }
    let legs = [(beacon.centre, beacon.bend), (beacon.bend, beacon.end)];
    let meets_a_wall = wall_layout(state.wall_layout).is_some_and(|row| {
        row.walls.iter().map(wall_for_a_path).any(|blocked| {
            legs.iter()
                .any(|&(from, to)| segment_touches_rect(from, to, &blocked))
        })
    });
    if meets_a_wall {
        return Err(BeaconFault::MeetsWall);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
