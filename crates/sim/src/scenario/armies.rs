//! Building the armies of a scenario: the match state its battle is created
//! from, and units placed one by one.

use crate::data::{Card, Tech, UnitKind, pack, techs_for};
use crate::field::build_fields;
use crate::num::{Fx, PackId, Slot, UnitId, Vec2};
use crate::rules::{HeldCard, MatchState, OwnedTech, PlacedPack};
use crate::state::{BattleState, Unit};

/// The point (`x`, `y`) in whole arena units.
pub(super) fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// The fifteen kinds the scenarios written before the Summoner hold
/// (section 13.8): `walls-N`, `ffa-8` and `ffa4-1` field each of these and
/// no Summoner, and the players of the benchmark scenarios own the techs of
/// these and none of the Summoner's (section 21.12), so each still ends as
/// it did. The Summoner's scenarios name it themselves.
pub(super) const FIFTEEN_KINDS: [UnitKind; 15] = [
    UnitKind::Striker,
    UnitKind::Sentinel,
    UnitKind::Ranger,
    UnitKind::Scout,
    UnitKind::Bruiser,
    UnitKind::Artillery,
    UnitKind::Chaff,
    UnitKind::Sniper,
    UnitKind::Skirmisher,
    UnitKind::Dragoon,
    UnitKind::Berserker,
    UnitKind::Shield,
    UnitKind::Interceptor,
    UnitKind::Echo,
    UnitKind::Seeder,
];

/// Gives the player in `slot` every tech of `kind`, in the order of section
/// 12.3.
pub(super) fn own_every_tech_of(state: &mut MatchState, slot: Slot, kind: UnitKind) {
    own_techs(state, slot, kind, techs_for(kind));
}

/// Gives the player in `slot` the techs `techs` for `kind`, in that order.
pub(super) fn own_techs(state: &mut MatchState, slot: Slot, kind: UnitKind, techs: &[Tech]) {
    if let Some(player) = state.player_mut(slot) {
        player
            .techs
            .extend(techs.iter().map(|&tech| OwnedTech { kind, tech }));
    }
}

/// Gives the player in `slot` the cards `cards`, none of which has a kind
/// or a tech, as taken in round 1. No offer is made and no gold is spent.
pub(super) fn hold_cards(state: &mut MatchState, slot: Slot, cards: &[Card]) {
    if let Some(player) = state.player_mut(slot) {
        player.cards.extend(cards.iter().map(|&card| HeldCard {
            card,
            kind: None,
            tech: None,
            round: 1,
            used: false,
        }));
    }
}

/// Places a pack of `kind` for the player in `slot`, centred on `centre`,
/// with the next free unit counter as its first unit's, as R8.22 numbers a
/// bought pack, and round 1 as the round it was placed in. No gold is
/// spent and no placement rule is checked (section 9.3): a caller that
/// wants R8.24 asks `check_placement` first.
///
/// The fixed scenarios place every pack with it, and so do the battles of
/// `mech-harness balance` (section 13.5).
pub fn place_pack(state: &mut MatchState, slot: Slot, kind: UnitKind, centre: Vec2, rotated: bool) {
    if let Some(player) = state.player_mut(slot) {
        let first_unit_id = UnitId::from_parts(slot, player.next_unit_counter);
        player
            .packs
            .push(PlacedPack::new(kind, centre, rotated, first_unit_id, 1));
        player.next_unit_counter += pack(kind).size;
    }
}

/// Adds a unit of `kind` with ID `id` at `pos` to `battle`, created as R8.14
/// creates a pack's unit: its owner from the ID, its own pack, full HP and
/// its barrier HP. The caller sorts the units and builds the fields once
/// every unit is in ([`finish`]).
fn add_unit(battle: &mut BattleState, id: UnitId, kind: UnitKind, pos: Vec2) {
    let Some(owner) = battle.player(id.owner()) else {
        return;
    };
    let stats = &owner.stats[kind as usize];
    let unit = Unit::at_full_strength(id, owner.slot, owner.team, kind, PackId(id.0), pos, stats);
    battle.units.push(unit);
}

/// Adds the first `count` units of `army`, kinds with their counts in
/// order, to `battle` for the player in `slot`: unit number p (from 0) has
/// the counter p + 1 and stands at `place(p)`. Every benchmark scenario
/// fills its armies with it; the caller ends with [`finish`].
pub(super) fn add_army(
    battle: &mut BattleState,
    slot: Slot,
    army: &[(UnitKind, u32)],
    count: u32,
    place: impl Fn(u32) -> Vec2,
) {
    for p in 0..count {
        let Some(kind) = kind_of_unit(army, p) else {
            continue;
        };
        add_unit(battle, UnitId::from_parts(slot, p + 1), kind, place(p));
    }
}

/// Puts the units of `battle` in ID order and builds every team's field
/// from their positions (R8.14).
pub(super) fn finish(battle: &mut BattleState) {
    battle.units.sort_by_key(|unit| unit.id);
    build_fields(battle);
}

/// Unit number `p` (from 0) of an army given as kinds with their counts, in
/// order; `None` past its end.
fn kind_of_unit(army: &[(UnitKind, u32)], p: u32) -> Option<UnitKind> {
    let mut first = 0;
    for &(kind, count) in army {
        if p < first + count {
            return Some(kind);
        }
        first += count;
    }
    None
}
